<?php

namespace Tests\Feature;

use App\Enums\ApiKeyScope;
use App\Enums\SettingNames;
use App\Http\Controllers\AuthController;
use App\Models\CrowdinUser;
use App\Models\DiscordUser;
use App\Models\TranslationCreditOverride;
use App\Models\User;
use App\Services\ApiKeys\ApiKeyService;
use Illuminate\Foundation\Testing\DatabaseTransactions;
use Illuminate\Support\Facades\Http;
use Laravel\Socialite\Facades\Socialite;
use Laravel\Socialite\Two\AbstractProvider;
use Mockery;
use SocialiteProviders\Manager\OAuth2\User as SocialiteUser;
use Tests\Support\CreatesApiFixtures;
use Tests\TestCase;

/**
 * Unlinking a Discord or Crowdin account from the profile: the connection is removed without deleting the
 * account row (its settings and credit overrides stay with it), it can then be linked to another HammerTime
 * account, and the only Discord login account cannot be unlinked.
 */
class ConnectedAccountUnlinkTest extends TestCase {
  use DatabaseTransactions, CreatesApiFixtures;

  protected function setUp():void {
    parent::setUp();
    if (!config('auth.login_enabled')){
      $this->markTestSkipped('Login is disabled, the OAuth routes are not registered');
    }
    // Nothing in here may reach the providers. The font CSS is faked because rendering an error page
    // (404 for another user's account) loads it through the Http client too, SSR is off so rendering
    // that page does not try to reach the local SSR server through the Http client either, and Discord
    // token revocation on unlink is faked (with test credentials) for the same reason
    config(['inertia.ssr.enabled' => false, 'services.discord.client_id' => 'test-client-id', 'services.discord.client_secret' => 'test-client-secret']);
    Http::fake([
      'https://fonts.googleapis.com/*' => Http::response(''),
      'https://discord.com/api/oauth2/token/revoke' => Http::response('', 200),
    ]);
    Http::preventStrayRequests();
  }

  protected function tearDown():void {
    $this->forgetCreatedDiscordUsersSettings();
    Mockery::close();
    parent::tearDown();
  }

  private function createLinkedDiscordUser(User $user):DiscordUser {
    $discordUser = $this->createDiscordUser($user);
    $discordUser->forceFill([
      'access_token' => 'discord-access-token',
      'refresh_token' => 'discord-refresh-token',
      'scopes' => 'identify',
      'token_expires' => now()->addWeek(),
    ])->save();

    return $discordUser;
  }

  private function createCrowdinUser(?User $user = null):CrowdinUser {
    return CrowdinUser::create([
      'id' => random_int(1_000_000, 9_999_999),
      'username' => 'translator',
      'user_id' => $user?->id,
    ]);
  }

  /**
   * Stands in for the provider after the `state` check passed, returning the given account
   */
  private function fakeProviderUser(string $provider, SocialiteUser $account):void {
    $driver = Mockery::mock(AbstractProvider::class);
    $driver->shouldReceive('redirectUrl')->andReturnSelf();
    $driver->shouldReceive('user')->andReturn($account);
    Socialite::shouldReceive('driver')->with($provider)->andReturn($driver);
  }

  private static function discordAccount(int $id):SocialiteUser {
    return (new SocialiteUser())
      ->setRaw(['id' => (string)$id, 'username' => 'from-discord', 'global_name' => null, 'discriminator' => '0', 'avatar' => null])
      ->map(['id' => (string)$id])
      ->setToken('access-token')
      ->setRefreshToken('refresh-token')
      ->setExpiresIn(604800)
      ->setAccessTokenResponseBody(['scope' => 'identify']);
  }

  private static function crowdinAccount(int $id):SocialiteUser {
    return (new SocialiteUser())
      ->setRaw(['id' => $id])
      ->map(['id' => $id, 'name' => 'translator', 'nickname' => 'translator', 'avatar' => null])
      ->setToken('access-token')
      ->setRefreshToken('refresh-token')
      ->setExpiresIn(3600)
      ->setAccessTokenResponseBody([]);
  }

  public function test_guests_can_not_unlink_accounts():void {
    $user = $this->createUser();
    $discordUser = $this->createDiscordUser($user);
    $this->createDiscordUser($user);
    $crowdinUser = $this->createCrowdinUser($user);

    $this->delete("/profile/discord-users/{$discordUser->id}")->assertRedirect();
    $this->delete("/profile/crowdin-users/{$crowdinUser->id}")->assertRedirect();

    $this->assertSame($user->id, $discordUser->refresh()->user_id);
    $this->assertSame($user->id, $crowdinUser->refresh()->user_id);
  }

  public function test_a_user_can_unlink_a_discord_account_when_another_one_stays_linked():void {
    $user = $this->createUser();
    $unlinked = $this->createLinkedDiscordUser($user);
    $unlinked->settings()->create(['setting' => SettingNames::FORMAT->value, 'value' => 'default']);
    $staying = $this->createDiscordUser($user);

    $this->actingAs($user)
      ->delete("/profile/discord-users/{$unlinked->id}")
      ->assertRedirect(route('profile.edit', ['locale' => 'en']));

    $unlinked->refresh();
    $this->assertNull($unlinked->user_id, 'The account is unlinked');
    $this->assertNull($unlinked->access_token, 'Its OAuth tokens are cleared');
    $this->assertNull($unlinked->refresh_token);
    $this->assertNull($unlinked->scopes);
    $this->assertNull($unlinked->token_expires);
    $this->assertSame(1, $unlinked->settings()->count(), 'Its settings are kept with the account');
    $this->assertSame($user->id, $staying->refresh()->user_id);
    $this->assertAuthenticatedAs($user);
    Http::assertSent(fn($request) => $request->url() === 'https://discord.com/api/oauth2/token/revoke'
      && $request['token'] === 'discord-refresh-token'
      && $request['token_type_hint'] === 'refresh_token'
      && $request['client_id'] === 'test-client-id'
      && $request['client_secret'] === 'test-client-secret');
  }

  public function test_unlinking_a_discord_account_still_works_when_revoking_its_token_fails():void {
    Http::fake(['https://discord.com/api/oauth2/token/revoke' => fn() => throw new \Illuminate\Http\Client\ConnectionException('refused')]);
    $user = $this->createUser();
    $unlinked = $this->createLinkedDiscordUser($user);
    $this->createDiscordUser($user);

    $this->actingAs($user)
      ->delete("/profile/discord-users/{$unlinked->id}")
      ->assertRedirect(route('profile.edit', ['locale' => 'en']));

    $unlinked->refresh();
    $this->assertNull($unlinked->user_id, 'The account is unlinked even though revocation could not reach Discord');
    $this->assertNull($unlinked->refresh_token, 'The token is still cleared locally');
  }

  public function test_the_only_discord_account_can_not_be_unlinked():void {
    $user = $this->createUser();
    $only = $this->createLinkedDiscordUser($user);

    $this->actingAs($user)
      ->delete("/profile/discord-users/{$only->id}")
      ->assertForbidden();

    $only->refresh();
    $this->assertSame($user->id, $only->user_id, 'The login account stays linked');
    $this->assertSame('discord-refresh-token', $only->refresh_token, 'And its token is not revoked or cleared');
    $this->assertFalse(
      Http::recorded()->contains(fn($pair) => str_contains($pair[0]->url(), 'discord.com/api/oauth2/token/revoke')),
      'No revocation is attempted',
    );
  }

  public function test_a_user_can_not_unlink_another_users_discord_account():void {
    $owner = $this->createUser('Owner');
    // Two accounts, so the sole-account guard is not what stops this
    $owned = $this->createDiscordUser($owner);
    $this->createDiscordUser($owner);
    $other = $this->createUser('Other');
    $this->createDiscordUser($other);

    $this->actingAs($other)
      ->delete("/profile/discord-users/{$owned->id}")
      ->assertNotFound();

    $this->assertSame($owner->id, $owned->refresh()->user_id);
  }

  public function test_unlinking_a_discord_account_stops_api_keys_acting_as_it():void {
    $user = $this->createUser();
    $unlinked = $this->createDiscordUser($user);
    $this->createDiscordUser($user);
    $service = app(ApiKeyService::class);
    $key = $service->create($user, $unlinked, 'Script', [ApiKeyScope::SETTINGS_READ->value]);
    $this->assertNotNull($service->validate($key->plainTextToken));

    $this->actingAs($user)->delete("/profile/discord-users/{$unlinked->id}")->assertRedirect();

    $this->assertNull($service->validate($key->plainTextToken), 'The key follows the account, which is no longer linked to its owner');
  }

  public function test_a_user_can_unlink_their_only_crowdin_account_and_its_overrides_are_kept():void {
    $user = $this->createUser();
    $crowdinUser = $this->createCrowdinUser($user);
    $crowdinUser->forceFill([
      'access_token' => 'crowdin-access-token',
      'refresh_token' => 'crowdin-refresh-token',
      'scopes' => 'project.status',
      'token_expires' => now()->addDay(),
    ])->save();
    TranslationCreditOverride::create([
      'crowdin_user_id' => $crowdinUser->id,
      'language_code' => 'de',
      'created_by' => $user->id,
      'display_name' => 'Kept Name',
    ]);

    $this->actingAs($user)
      ->delete("/profile/crowdin-users/{$crowdinUser->id}")
      ->assertRedirect(route('profile.edit', ['locale' => 'en']));

    $crowdinUser->refresh();
    $this->assertNull($crowdinUser->user_id, 'The account is unlinked');
    $this->assertNull($crowdinUser->access_token, 'Its OAuth tokens are cleared');
    $this->assertNull($crowdinUser->refresh_token);
    $this->assertNull($crowdinUser->scopes);
    $this->assertNull($crowdinUser->token_expires);
    $this->assertSame(1, $crowdinUser->creditOverrides()->count(), 'Its credit overrides are kept with the account');
  }

  public function test_a_user_can_not_unlink_another_users_crowdin_account():void {
    $owner = $this->createUser('Owner');
    $owned = $this->createCrowdinUser($owner);
    $other = $this->createUser('Other');

    $this->actingAs($other)
      ->delete("/profile/crowdin-users/{$owned->id}")
      ->assertNotFound();

    $this->assertSame($owner->id, $owned->refresh()->user_id);
  }

  public function test_an_unlinked_discord_account_can_be_linked_to_another_user():void {
    $from = $this->createUser('From');
    $moved = $this->createDiscordUser($from);
    $this->createDiscordUser($from);
    $to = $this->createUser('To');

    $this->actingAs($from)->delete("/profile/discord-users/{$moved->id}")->assertRedirect();
    $this->assertNull($moved->refresh()->user_id);

    $this->fakeProviderUser('discord', self::discordAccount((int)$moved->id));
    $this->actingAs($to)
      ->withSession(['account_link' => ['provider' => 'discord', 'user_id' => $to->id]])
      ->get('/oauth/callback-auth/discord?code=valid&state=valid')
      ->assertRedirect(route('profile.edit', ['locale' => 'en']))
      ->assertSessionMissing('inertia.flash_data.'.AuthController::ACCOUNT_LINK_ERROR_FLASH_KEY);

    $this->assertSame($to->id, $moved->refresh()->user_id, 'The account moved to the user who authorized it');
  }

  public function test_an_unlinked_crowdin_account_can_be_linked_to_another_user():void {
    $from = $this->createUser('From');
    $moved = $this->createCrowdinUser($from);
    $to = $this->createUser('To');

    $this->actingAs($from)->delete("/profile/crowdin-users/{$moved->id}")->assertRedirect();
    $this->assertNull($moved->refresh()->user_id);

    $this->fakeProviderUser('crowdin', self::crowdinAccount((int)$moved->id));
    $this->actingAs($to)
      ->withSession(['account_link' => ['provider' => 'crowdin', 'user_id' => $to->id]])
      ->get('/oauth/callback-auth/crowdin?code=valid&state=valid')
      ->assertRedirect(route('profile.edit', ['locale' => 'en']))
      ->assertSessionMissing('inertia.flash_data.'.AuthController::ACCOUNT_LINK_ERROR_FLASH_KEY);

    $this->assertSame($to->id, $moved->refresh()->user_id, 'The account moved to the user who authorized it');
  }

  public function test_a_discord_account_whose_owner_was_deleted_can_be_linked():void {
    $owner = $this->createUser('Owner');
    $orphaned = $this->createDiscordUser($owner);
    $owner->delete();
    $this->assertNotNull($orphaned->refresh()->user_id, 'Deleting the HammerTime account leaves the Discord row behind');

    $other = $this->createUser('Other');
    $this->fakeProviderUser('discord', self::discordAccount((int)$orphaned->id));

    $this->actingAs($other)
      ->withSession(['account_link' => ['provider' => 'discord', 'user_id' => $other->id]])
      ->get('/oauth/callback-auth/discord?code=valid&state=valid')
      ->assertRedirect(route('profile.edit', ['locale' => 'en']))
      ->assertSessionMissing('inertia.flash_data.'.AuthController::ACCOUNT_LINK_ERROR_FLASH_KEY);

    $this->assertSame($other->id, $orphaned->refresh()->user_id, 'There is nobody left to take the account away from');
  }
}
