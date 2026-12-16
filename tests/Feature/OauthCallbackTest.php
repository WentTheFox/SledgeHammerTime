<?php

namespace Tests\Feature;

use App\Http\Controllers\AuthController;
use App\Models\CrowdinUser;
use App\Models\DiscordUser;
use App\Models\User;
use Illuminate\Foundation\Testing\DatabaseTransactions;
use Illuminate\Support\Facades\Http;
use Laravel\Socialite\Facades\Socialite;
use Laravel\Socialite\Two\AbstractProvider;
use Mockery;
use SocialiteProviders\Manager\OAuth2\User as SocialiteUser;
use Tests\Support\CreatesApiFixtures;
use Tests\TestCase;

/**
 * Logging in with Discord and linking more accounts: a callback is only accepted from the visitor who started it (the OAuth
 * `state`), and an account that already belongs to another HammerTime user is never moved over.
 */
class OauthCallbackTest extends TestCase {
  use DatabaseTransactions, CreatesApiFixtures;

  protected function setUp():void {
    parent::setUp();
    if (!config('auth.login_enabled')){
      $this->markTestSkipped('Login is disabled, the OAuth routes are not registered');
    }
    // Nothing in here may reach the providers: a refused callback must fail before the code is exchanged
    Http::preventStrayRequests();
  }

  protected function tearDown():void {
    $this->forgetCreatedDiscordUsersSettings();
    Mockery::close();
    parent::tearDown();
  }

  /**
   * The session of someone who pressed the link button on their profile
   *
   * @return array<string, array{provider: string, user_id: int|string}>
   */
  private static function startedLinking(User $user, string $provider = 'discord'):array {
    return ['account_link' => ['provider' => $provider, 'user_id' => $user->id]];
  }

  private static function randomDiscordId():int {
    return random_int(100_000_000_000_000_000, 900_000_000_000_000_000);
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

  public function test_the_redirect_to_discord_carries_a_state_that_is_kept_in_the_session():void {
    $response = $this->get('/en/oauth/redirect/discord')->assertRedirect();

    parse_str((string)parse_url($response->headers->get('Location'), PHP_URL_QUERY), $query);
    $this->assertNotEmpty($query['state'] ?? null, 'The authorization URL has a state');
    $this->assertSame($query['state'], session('state'), 'The same state is expected back on the callback');
  }

  public function test_a_logged_in_visitor_opening_a_callback_they_did_not_start_links_nothing():void {
    $victim = $this->createUser('Victim');
    $attackerDiscordId = self::randomDiscordId();

    // The attack: a callback URL with a code that belongs to someone else, opened by a logged-in visitor who never left the site
    $this->actingAs($victim)
      ->withSession(self::startedLinking($victim))
      ->get("/oauth/callback-auth/discord?code=someone-elses-code&state=forged")
      ->assertRedirect(route('profile.edit', ['locale' => 'en']))
      ->assertSessionHas('inertia.flash_data.'.AuthController::ACCOUNT_LINK_ERROR_FLASH_KEY, AuthController::ACCOUNT_LINK_ERROR_EXPIRED);

    $this->assertNull(DiscordUser::find($attackerDiscordId));
    $this->assertSame(0, $victim->discordUsers()->count());
    $this->assertAuthenticatedAs($victim);
  }

  public function test_a_callback_with_a_state_that_does_not_match_the_session_is_refused():void {
    $user = $this->createUser();

    $this->actingAs($user)
      ->withSession(['state' => 'the-real-one', ...self::startedLinking($user)])
      ->get('/oauth/callback-auth/discord?code=some-code&state=a-different-one')
      ->assertRedirect(route('profile.edit', ['locale' => 'en']));

    $this->assertSame(0, $user->discordUsers()->count());
  }

  public function test_a_guest_opening_a_callback_they_did_not_start_is_not_logged_in():void {
    $this->get('/oauth/callback/discord?code=someone-elses-code&state=forged')->assertRedirect('/');

    $this->assertGuest();
  }

  public function test_a_discord_account_of_another_user_is_not_moved_to_the_current_one():void {
    $owner = $this->createUser('Owner');
    $owned = $this->createDiscordUser($owner);
    $other = $this->createUser('Other');
    $this->fakeProviderUser('discord', self::discordAccount($owned->id));

    $this->actingAs($other)
      ->withSession(self::startedLinking($other))
      ->get('/oauth/callback-auth/discord?code=valid&state=valid')
      ->assertRedirect(route('profile.edit', ['locale' => 'en']))
      ->assertSessionHas('inertia.flash_data.'.AuthController::ACCOUNT_LINK_ERROR_FLASH_KEY, AuthController::ACCOUNT_LINK_ERROR_LINKED_ELSEWHERE);

    $owned->refresh();
    $this->assertSame($owner->id, $owned->user_id, 'The account stays with its owner');
    $this->assertNotSame('from-discord', $owned->name, 'Nothing about it is overwritten either');
  }

  public function test_a_discord_account_that_is_not_linked_yet_is_linked_to_the_current_user():void {
    $user = $this->createUser();
    $discordId = self::randomDiscordId();
    $this->fakeProviderUser('discord', self::discordAccount($discordId));

    $this->actingAs($user)
      ->withSession(self::startedLinking($user))
      ->get('/oauth/callback-auth/discord?code=valid&state=valid')
      ->assertRedirect(route('profile.edit', ['locale' => 'en']))
      ->assertSessionMissing('inertia.flash_data.'.AuthController::ACCOUNT_LINK_ERROR_FLASH_KEY);

    $this->createdDiscordUsers[] = $linked = DiscordUser::findOrFail($discordId);
    $this->assertSame($user->id, $linked->user_id);
  }

  public function test_relinking_a_discord_account_the_user_already_has_refreshes_it():void {
    $user = $this->createUser();
    $discordUser = $this->createDiscordUser($user);
    $this->fakeProviderUser('discord', self::discordAccount($discordUser->id));

    $this->actingAs($user)
      ->withSession(self::startedLinking($user))
      ->get('/oauth/callback-auth/discord?code=valid&state=valid')
      ->assertRedirect(route('profile.edit', ['locale' => 'en']))
      ->assertSessionMissing('inertia.flash_data.'.AuthController::ACCOUNT_LINK_ERROR_FLASH_KEY);

    $discordUser->refresh();
    $this->assertSame($user->id, $discordUser->user_id);
    $this->assertSame('from-discord', $discordUser->name, 'The profile data is updated from Discord');
  }

  public function test_a_crowdin_account_of_another_user_is_not_moved_to_the_current_one():void {
    $owner = $this->createUser('Owner');
    $other = $this->createUser('Other');
    $crowdinId = random_int(1_000_000, 9_999_999);
    $crowdinUser = CrowdinUser::create(['id' => $crowdinId, 'username' => 'translator', 'user_id' => $owner->id]);
    $this->fakeProviderUser('crowdin', (new SocialiteUser())
      ->setRaw(['id' => $crowdinId])
      ->map(['id' => $crowdinId, 'name' => 'intruder', 'nickname' => 'intruder', 'avatar' => null])
      ->setToken('access-token')
      ->setRefreshToken('refresh-token')
      ->setExpiresIn(3600)
      ->setAccessTokenResponseBody([]));

    $this->actingAs($other)
      ->withSession(self::startedLinking($other, 'crowdin'))
      ->get('/oauth/callback-auth/crowdin?code=valid&state=valid')
      ->assertRedirect(route('profile.edit', ['locale' => 'en']))
      ->assertSessionHas('inertia.flash_data.'.AuthController::ACCOUNT_LINK_ERROR_FLASH_KEY, AuthController::ACCOUNT_LINK_ERROR_LINKED_ELSEWHERE);

    $crowdinUser->refresh();
    $this->assertSame($owner->id, $crowdinUser->user_id);
    $this->assertSame('translator', $crowdinUser->username);
  }

  public function test_nothing_is_linked_unless_linking_was_started_from_the_profile():void {
    $user = $this->createUser();
    $discordId = self::randomDiscordId();
    $this->fakeProviderUser('discord', self::discordAccount($discordId));

    $this->actingAs($user)
      ->get('/oauth/callback-auth/discord?code=valid&state=valid')
      ->assertRedirect(route('profile.edit', ['locale' => 'en']))
      ->assertSessionHas('inertia.flash_data.'.AuthController::ACCOUNT_LINK_ERROR_FLASH_KEY, AuthController::ACCOUNT_LINK_ERROR_EXPIRED);

    $this->assertNull(DiscordUser::find($discordId));
  }

  public function test_a_plain_link_cannot_start_linking():void {
    $user = $this->createUser();

    foreach (['discord', 'crowdin'] as $provider){
      $this->actingAs($user)
        ->get("/en/oauth/redirect/$provider")
        ->assertRedirect(route('profile.edit', ['locale' => 'en']));
    }
  }

  public function test_linking_started_by_one_person_does_not_finish_for_another():void {
    $starter = $this->createUser('Starter');
    $other = $this->createUser('Other');
    $discordId = self::randomDiscordId();
    $this->fakeProviderUser('discord', self::discordAccount($discordId));

    $this->actingAs($other)
      ->withSession(self::startedLinking($starter))
      ->get('/oauth/callback-auth/discord?code=valid&state=valid');

    $this->assertNull(DiscordUser::find($discordId));
  }

  public function test_linking_started_for_one_provider_does_not_finish_for_another():void {
    $user = $this->createUser();
    $discordId = self::randomDiscordId();
    $this->fakeProviderUser('discord', self::discordAccount($discordId));

    $this->actingAs($user)
      ->withSession(self::startedLinking($user, 'crowdin'))
      ->get('/oauth/callback-auth/discord?code=valid&state=valid');

    $this->assertNull(DiscordUser::find($discordId));
  }

  public function test_one_start_links_one_account():void {
    $user = $this->createUser();
    $discordUser = $this->createDiscordUser($user);
    $this->fakeProviderUser('discord', self::discordAccount($discordUser->id));

    $this->actingAs($user)
      ->withSession(self::startedLinking($user))
      ->get('/oauth/callback-auth/discord?code=valid&state=valid')
      ->assertSessionMissing('account_link');
  }

  public function test_the_profile_button_is_sent_on_to_the_provider_with_a_full_page_visit():void {
    $user = $this->createUser();

    $this->actingAs($user)
      ->post('/profile/account-links/crowdin?locale=de', [], ['X-Inertia' => 'true'])
      ->assertStatus(409)
      ->assertHeader('X-Inertia-Location', route('oauthRedirect', ['locale' => 'de', 'provider' => 'crowdin']))
      ->assertSessionHas('account_link', ['provider' => 'crowdin', 'user_id' => $user->id]);
  }

}
