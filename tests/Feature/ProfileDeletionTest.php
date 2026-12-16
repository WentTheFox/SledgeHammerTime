<?php

namespace Tests\Feature;

use App\Enums\ApiKeyScope;
use App\Enums\SettingNames;
use App\Models\CrowdinUser;
use App\Models\DiscordUser;
use App\Models\PersonalAccessToken;
use App\Models\Translator;
use App\Models\User;
use App\Services\ApiKeys\ApiKeyService;
use Illuminate\Foundation\Testing\DatabaseTransactions;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\URL;
use Tests\Support\CreatesApiFixtures;
use Tests\TestCase;

/**
 * Deleting an account from the profile page removes what belongs to the website account, not only the users row.
 */
class ProfileDeletionTest extends TestCase {
  use DatabaseTransactions, CreatesApiFixtures;

  protected function tearDown():void {
    $this->forgetCreatedDiscordUsersSettings();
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
    $discordUser->settings()->create(['setting' => SettingNames::FORMAT->value, 'value' => 'default']);

    return $discordUser;
  }

  public function test_deleting_an_account_removes_its_api_keys_and_unlinks_its_discord_accounts():void {
    $user = $this->createUser('Leaving');
    $discordUser = $this->createLinkedDiscordUser($user);
    $key = app(ApiKeyService::class)->create($user, $discordUser, 'Script', [ApiKeyScope::SETTINGS_READ->value]);
    $crowdinUser = CrowdinUser::create(['id' => random_int(1_000_000, 9_999_999), 'username' => 'translator', 'user_id' => $user->id]);

    $this->actingAs($user)->delete('/profile')->assertRedirect('/');

    $this->assertGuest();
    $this->assertNull(User::find($user->id));

    $this->assertSame(0, PersonalAccessToken::where('tokenable_id', $user->id)->count(), 'No API key rows are left behind');
    $this->assertNull(app(ApiKeyService::class)->validate($key->plainTextToken));

    $discordUser = DiscordUser::findOrFail($discordUser->id);
    $this->assertNull($discordUser->user_id, 'The Discord account no longer points at the deleted user');
    $this->assertNull($discordUser->access_token);
    $this->assertNull($discordUser->refresh_token);
    $this->assertNull($discordUser->scopes);
    $this->assertNull($discordUser->token_expires);
    $this->assertSame(0, $discordUser->settings()->count(), 'The Discord account\'s settings are deleted with the website account');

    $this->assertNull(CrowdinUser::find($crowdinUser->id));
  }

  public function test_a_translator_can_delete_their_account():void {
    $user = $this->createUser('Leaving');
    $crowdinUser = CrowdinUser::create([
      'id' => random_int(1_000_000, 4_999_999),
      'username' => 'leaving',
      'user_id' => $user->id,
      'access_token' => 'crowdin-access-token',
      'refresh_token' => 'crowdin-refresh-token',
      'scopes' => 'project',
      'token_expires' => now()->addWeek(),
    ]);
    $translator = $crowdinUser->translators()->create(['project_id' => 1, 'language_code' => 'hu']);
    $other = $this->createUser('Staying');
    $otherCrowdinUser = CrowdinUser::create(['id' => random_int(5_000_000, 9_999_999), 'username' => 'staying', 'user_id' => $other->id]);
    $otherTranslator = $otherCrowdinUser->translators()->create(['project_id' => 1, 'language_code' => 'hu']);

    $this->actingAs($user)->delete('/profile')->assertRedirect('/');

    $this->assertNull(User::find($user->id));
    $this->assertNotNull(Translator::find($translator->id), 'Translation credits are public and outlive the website account');
    $crowdinUser = CrowdinUser::findOrFail($crowdinUser->id);
    $this->assertNull($crowdinUser->user_id);
    $this->assertNull($crowdinUser->access_token);
    $this->assertNull($crowdinUser->refresh_token);
    $this->assertNull($crowdinUser->scopes);
    $this->assertNull($crowdinUser->token_expires);
    $this->assertNotNull(Translator::find($otherTranslator->id));
    $this->assertSame($other->id, CrowdinUser::findOrFail($otherCrowdinUser->id)->user_id);
  }

  public function test_deleting_an_account_leaves_other_accounts_alone():void {
    $user = $this->createUser('Leaving');
    $this->createLinkedDiscordUser($user);
    $other = $this->createUser('Staying');
    $otherDiscordUser = $this->createLinkedDiscordUser($other);
    $otherKey = app(ApiKeyService::class)->create($other, $otherDiscordUser, 'Their script', [ApiKeyScope::SETTINGS_READ->value]);

    $this->actingAs($user)->delete('/profile')->assertRedirect('/');

    $otherDiscordUser = DiscordUser::findOrFail($otherDiscordUser->id);
    $this->assertSame($other->id, $otherDiscordUser->user_id);
    $this->assertSame('discord-access-token', $otherDiscordUser->access_token);
    $this->assertSame(1, $otherDiscordUser->settings()->count(), 'Settings of other users\' Discord accounts are kept');
    $this->assertNotNull(app(ApiKeyService::class)->validate($otherKey->plainTextToken));
  }

  public function test_deleting_an_account_revokes_its_discord_tokens_with_discord():void {
    config(['services.discord.client_id' => 'test-client-id', 'services.discord.client_secret' => 'test-client-secret']);
    Http::fake(['https://discord.com/api/oauth2/token/revoke' => Http::response('', 200)]);
    $user = $this->createUser('Leaving');
    $this->createLinkedDiscordUser($user);

    $this->actingAs($user)->delete('/profile')->assertRedirect('/');

    Http::assertSent(fn($request) => $request->url() === 'https://discord.com/api/oauth2/token/revoke'
      && $request['token'] === 'discord-refresh-token'
      && $request['token_type_hint'] === 'refresh_token'
      && $request['client_id'] === 'test-client-id');
  }

  public function test_a_discord_account_of_a_deleted_user_can_be_used_to_log_in_again():void {
    $user = $this->createUser('Leaving');
    $discordUser = $this->createLinkedDiscordUser($user);
    $this->actingAs($user)->delete('/profile');
    $this->app['auth']->forgetGuards();

    $link = URL::temporarySignedRoute('botLogin', now()->addMinutes(5), [
      'discordUserId' => $discordUser->id,
      'locale' => 'en',
      'name' => 'tester',
      'discriminator' => 0,
    ]);
    $this->post($link)->assertRedirect();

    $discordUser->refresh();
    $this->assertNotNull($discordUser->user_id, 'A fresh website account is created on the next login');
    $this->assertNotSame($user->id, $discordUser->user_id);
    $this->assertAuthenticatedAs($discordUser->user);
  }

  public function test_the_migration_cleans_up_what_earlier_deletions_left_behind():void {
    $user = $this->createUser('Deleted before the fix');
    $discordUser = $this->createLinkedDiscordUser($user);
    $key = app(ApiKeyService::class)->create($user, $discordUser, 'Orphan', [ApiKeyScope::SETTINGS_READ->value]);
    $other = $this->createUser('Still here');
    $otherDiscordUser = $this->createLinkedDiscordUser($other);
    app(ApiKeyService::class)->create($other, $otherDiscordUser, 'Kept', [ApiKeyScope::SETTINGS_READ->value]);
    // What deleting an account used to do: only the users row goes
    $user->delete();

    $migration = require database_path('migrations/2026_12_13_120000_clean_up_data_left_by_deleted_users.php');
    $migration->up();

    $this->assertNull(PersonalAccessToken::find($key->accessToken->getKey()));
    $discordUser = DiscordUser::findOrFail($discordUser->id);
    $this->assertNull($discordUser->user_id);
    $this->assertNull($discordUser->access_token);
    $this->assertSame(0, $discordUser->settings()->count(), 'Settings left behind by deleted users are removed too');

    $this->assertSame(1, $other->tokens()->count());
    $otherDiscordUser = DiscordUser::findOrFail($otherDiscordUser->id);
    $this->assertSame($other->id, $otherDiscordUser->user_id);
    $this->assertSame('discord-access-token', $otherDiscordUser->access_token);
    $this->assertSame(1, $otherDiscordUser->settings()->count());
  }
}
