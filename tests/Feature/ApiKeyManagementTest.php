<?php

namespace Tests\Feature;

use App\Enums\ApiKeyScope;
use App\Models\PersonalAccessToken;
use App\Services\ApiKeys\ApiKeyService;
use Illuminate\Console\Scheduling\Event;
use Illuminate\Console\Scheduling\Schedule;
use Illuminate\Foundation\Testing\DatabaseTransactions;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Queue;
use Illuminate\Testing\TestResponse;
use Inertia\Testing\AssertableInertia as Assert;
use Tests\Support\CreatesApiFixtures;
use Tests\TestCase;

class ApiKeyManagementTest extends TestCase {
  use DatabaseTransactions, CreatesApiFixtures;

  protected function setUp():void {
    parent::setUp();
    // Pages that list Discord accounts can refresh the ones that look stale, which must not reach Discord from a test
    Queue::fake();
    // The API page asks the API server for its OpenAPI document. Nothing in these tests is about that, and the address
    // comes from .env, which differs between machines.
    config(['services.public_api.url' => 'https://api.hammertime.cyou']);
    Http::fake(['https://api.hammertime.cyou/*' => Http::response('', 503)]);
    Cache::forget('public-api-openapi');
    Cache::forget('public-api-openapi-failed');
  }

  protected function tearDown():void {
    $this->forgetCreatedDiscordUsersSettings();
    parent::tearDown();
  }

  /**
   * @param array<string, mixed> $overrides
   *
   * @return array<string, mixed>
   */
  private function validPayload(string|int $discordUserId, array $overrides = []):array {
    return [
      'name' => 'My script',
      'discord_user_id' => (string)$discordUserId,
      'scopes' => ['timestamps:create', 'settings:read'],
      'expires_in_days' => 30,
      ...$overrides,
    ];
  }

  /**
   * @return array<string, mixed> The Inertia page object embedded in the HTML
   */
  private function pageData(TestResponse $response):array {
    preg_match('#<script data-page="app" type="application/json">(.*?)</script>#s', $response->getContent(), $matches);

    return json_decode($matches[1], true, flags: JSON_THROW_ON_ERROR);
  }

  private function apiPageUri():string {
    return route('api', ['locale' => 'en']);
  }

  public function test_the_api_page_is_public_and_lists_no_keys_for_guests():void {
    $this->get($this->apiPageUri())->assertOk()->assertInertia(fn(Assert $page) => $page
      ->component('Api/IndexComponent')
      ->where('apiUrl', 'https://api.hammertime.cyou')
      ->where('authenticated', false)
      ->where('apiKeys', [])
      ->where('discordUsers', []));
  }

  public function test_guests_can_not_manage_keys():void {
    $this->post('/api-keys', [])->assertRedirect();
    $this->delete('/api-keys/1')->assertRedirect();
    $this->assertSame(0, PersonalAccessToken::whereNotNull('discord_user_id')->where('name', 'My script')->count());
  }

  public function test_it_creates_a_key_for_a_linked_account_and_shows_it_once():void {
    $user = $this->createUser();
    $discordUser = $this->createDiscordUser($user);

    $this->actingAs($user)->post('/api-keys', $this->validPayload($discordUser->id))->assertRedirect($this->apiPageUri());

    $key = PersonalAccessToken::where('name', 'My script')->firstOrFail();
    $this->assertSame((string)$discordUser->id, $key->discord_user_id);
    $this->assertSame(['timestamps:create', 'settings:read'], $key->abilities);
    $this->assertTrue($key->expires_at->between(now()->addDays(29), now()->addDays(31)));

    // The only time the plaintext key is shown, and it is a working key
    $response = $this->actingAs($user)->get($this->apiPageUri());
    $response->assertInertia(fn(Assert $page) => $page->hasFlash('newApiKey.name', 'My script')->hasFlash('newApiKey.token'));
    $token = $this->pageData($response)['flash']['newApiKey']['token'];
    $this->assertMatchesRegularExpression('/^\d+\|htk_/', $token);
    $this->assertNotNull(app(ApiKeyService::class)->validate($token));
    $this->assertNotSame($token, $key->token, 'Only a hash is stored');

    $this->actingAs($user)->get($this->apiPageUri())->assertInertia(fn(Assert $page) => $page->missingFlash('newApiKey'));
  }

  public function test_it_redirects_to_the_api_page_in_the_url_locale_so_the_key_survives_to_the_page():void {
    $user = $this->createUser();
    $discordUser = $this->createDiscordUser($user);

    // en-GB is the locale in the URL, en_GB the one the app runs in, and a redirect to the latter is redirected again
    $response = $this->actingAs($user)->withSession(['app_locale' => 'en_GB'])->post('/api-keys', $this->validPayload($discordUser->id));

    $response->assertRedirect(route('api', ['locale' => 'en-GB']));
    $this->assertNotSame(302, $this->actingAs($user)->get($response->headers->get('Location'))->getStatusCode(), 'No second redirect');
  }

  public function test_it_rotates_a_key_into_a_new_one_with_the_same_settings():void {
    $user = $this->createUser();
    $discordUser = $this->createDiscordUser($user);
    $service = app(ApiKeyService::class);
    $old = $service->create($user, $discordUser, 'Rotating', [ApiKeyScope::SETTINGS_READ->value], now()->addDays(30));
    $oldPlain = $old->plainTextToken;

    $this->actingAs($user)->post("/api-keys/{$old->accessToken->getKey()}/rotate")->assertRedirect($this->apiPageUri());

    $new = PersonalAccessToken::where('name', 'Rotating')->sole();
    $this->assertNotEquals($old->accessToken->getKey(), $new->getKey());
    $this->assertSame((string)$discordUser->id, $new->discord_user_id);
    $this->assertSame([ApiKeyScope::SETTINGS_READ->value], $new->abilities);
    $this->assertTrue($new->expires_at->between(now()->addDays(29), now()->addDays(31)));
    $this->assertNull($service->validate($oldPlain), 'The old key stops working at once');

    $response = $this->actingAs($user)->get($this->apiPageUri());
    $response->assertInertia(fn(Assert $page) => $page->hasFlash('newApiKey.name', 'Rotating'));
    $this->assertNotNull($service->validate($this->pageData($response)['flash']['newApiKey']['token']));
  }

  public function test_a_key_without_an_expiry_stays_that_way_when_rotated():void {
    $user = $this->createUser();
    $discordUser = $this->createDiscordUser($user);
    $old = app(ApiKeyService::class)->create($user, $discordUser, 'Forever', [ApiKeyScope::SETTINGS_READ->value]);

    $this->actingAs($user)->post("/api-keys/{$old->accessToken->getKey()}/rotate")->assertRedirect();

    $this->assertNull(PersonalAccessToken::where('name', 'Forever')->sole()->expires_at);
  }

  public function test_it_will_not_rotate_the_key_of_someone_else_or_one_without_a_linked_account():void {
    $user = $this->createUser();
    $other = $this->createUser('Other');
    $otherKey = app(ApiKeyService::class)->create($other, $this->createDiscordUser($other), 'Not mine', [ApiKeyScope::SETTINGS_READ->value]);
    $plainToken = $user->createToken('Not an API key');

    $this->actingAs($user)->post("/api-keys/{$otherKey->accessToken->getKey()}/rotate")->assertNotFound();
    $this->actingAs($user)->post("/api-keys/{$plainToken->accessToken->getKey()}/rotate")->assertNotFound();
    $this->assertNotNull(app(ApiKeyService::class)->validate($otherKey->plainTextToken));
    $this->assertSame(1, PersonalAccessToken::where('name', 'Not mine')->count());
  }

  public function test_a_key_without_an_expiry_never_expires():void {
    $user = $this->createUser();
    $discordUser = $this->createDiscordUser($user);

    $this->actingAs($user)->post('/api-keys', $this->validPayload($discordUser->id, ['expires_in_days' => null]))->assertRedirect();

    $this->assertNull(PersonalAccessToken::where('name', 'My script')->firstOrFail()->expires_at);
  }

  public function test_it_will_not_create_a_key_for_an_account_that_is_not_linked_to_the_user():void {
    $user = $this->createUser();
    $someoneElsesAccount = $this->createDiscordUser($this->createUser('Someone else'));
    $unlinkedAccount = $this->createDiscordUser();

    foreach ([$someoneElsesAccount, $unlinkedAccount] as $discordUser){
      $this->actingAs($user)->post('/api-keys', $this->validPayload($discordUser->id))->assertSessionHasErrors('discord_user_id');
    }
    $this->assertSame(0, PersonalAccessToken::where('name', 'My script')->count());
  }

  public function test_it_validates_the_other_fields():void {
    $user = $this->createUser();
    $discordUser = $this->createDiscordUser($user);

    $this->actingAs($user)->post('/api-keys', $this->validPayload($discordUser->id, ['name' => '']))->assertSessionHasErrors('name');
    $this->actingAs($user)->post('/api-keys', $this->validPayload($discordUser->id, ['name' => str_repeat('a', 65)]))->assertSessionHasErrors('name');
    $this->actingAs($user)->post('/api-keys', $this->validPayload($discordUser->id, ['scopes' => []]))->assertSessionHasErrors('scopes');
    $this->actingAs($user)->post('/api-keys', $this->validPayload($discordUser->id, ['scopes' => ['everything']]))->assertSessionHasErrors('scopes.0');
    $this->actingAs($user)->post('/api-keys', $this->validPayload($discordUser->id, ['scopes' => [ApiKeyScope::ACT_AS_DISCORD_USER]]))->assertSessionHasErrors('scopes.0');
    $this->actingAs($user)->post('/api-keys', $this->validPayload($discordUser->id, ['expires_in_days' => 7]))->assertSessionHasErrors('expires_in_days');
    $this->assertSame(0, PersonalAccessToken::where('name', 'My script')->count());
  }

  public function test_it_limits_how_many_keys_a_user_can_have():void {
    $user = $this->createUser();
    $discordUser = $this->createDiscordUser($user);
    $service = app(ApiKeyService::class);
    for ($i = 0; $i < ApiKeyService::MAX_KEYS_PER_USER; $i++){
      $service->create($user, $discordUser, "Key $i", [ApiKeyScope::SETTINGS_READ->value]);
    }

    $this->actingAs($user)->post('/api-keys', $this->validPayload($discordUser->id))->assertSessionHasErrors('name');
    $this->assertSame(ApiKeyService::MAX_KEYS_PER_USER, $user->tokens()->count());
  }

  public function test_the_limit_covers_all_linked_discord_accounts_of_the_user():void {
    $user = $this->createUser();
    $first = $this->createDiscordUser($user);
    $second = $this->createDiscordUser($user);
    $service = app(ApiKeyService::class);
    for ($i = 0; $i < ApiKeyService::MAX_KEYS_PER_USER; $i++){
      $service->create($user, $i % 2 === 0 ? $first : $second, "Key $i", [ApiKeyScope::SETTINGS_READ->value]);
    }

    $this->actingAs($user)->post('/api-keys', $this->validPayload($second->id))->assertSessionHasErrors('name');
  }

  public function test_expired_keys_do_not_count_towards_the_limit():void {
    $user = $this->createUser();
    $discordUser = $this->createDiscordUser($user);
    $service = app(ApiKeyService::class);
    $keys = [];
    for ($i = 0; $i < ApiKeyService::MAX_KEYS_PER_USER; $i++){
      $keys[] = $service->create($user, $discordUser, "Key $i", [ApiKeyScope::SETTINGS_READ->value], now()->addDays(30));
    }
    $this->assertSame(ApiKeyService::MAX_KEYS_PER_USER, $service->countActiveFor($user));

    $keys[0]->accessToken->forceFill(['expires_at' => now()->subMinute()])->save();
    $this->assertSame(ApiKeyService::MAX_KEYS_PER_USER - 1, $service->countActiveFor($user));

    $this->actingAs($user)->post('/api-keys', $this->validPayload($discordUser->id, ['name' => 'Replacement']))->assertSessionHasNoErrors();
    $this->assertSame(1, $user->tokens()->where('name', 'Replacement')->count());
    $this->assertSame(1, $user->tokens()->where('name', 'Key 0')->count(), 'The expired key is still listed until it is pruned');
  }

  public function test_expired_keys_are_pruned_after_the_retention_period():void {
    $user = $this->createUser();
    $discordUser = $this->createDiscordUser($user);
    $service = app(ApiKeyService::class);
    $recentlyExpired = $service->create($user, $discordUser, 'Recently expired', [ApiKeyScope::SETTINGS_READ->value], now()->addDays(30));
    $longExpired = $service->create($user, $discordUser, 'Long expired', [ApiKeyScope::SETTINGS_READ->value], now()->addDays(30));
    $working = $service->create($user, $discordUser, 'Working', [ApiKeyScope::SETTINGS_READ->value]);
    $recentlyExpired->accessToken->forceFill(['expires_at' => now()->subHours(ApiKeyService::EXPIRED_KEY_RETENTION_HOURS - 1)])->save();
    $longExpired->accessToken->forceFill(['expires_at' => now()->subHours(ApiKeyService::EXPIRED_KEY_RETENTION_HOURS + 1)])->save();

    $this->artisan('sanctum:prune-expired', ['--hours' => ApiKeyService::EXPIRED_KEY_RETENTION_HOURS])->assertSuccessful();

    $remaining = $user->tokens()->pluck('name')->all();
    $this->assertContains('Recently expired', $remaining, 'Kept for a while, so it can still be rotated');
    $this->assertNotContains('Long expired', $remaining);
    $this->assertContains('Working', $remaining);
  }

  public function test_pruning_expired_keys_is_scheduled_with_the_retention_period():void {
    $events = collect(app(Schedule::class)->events())
      ->filter(fn(Event $event) => str_contains((string)$event->command, 'sanctum:prune-expired'));

    $this->assertCount(1, $events);
    $this->assertStringContainsString('--hours='.ApiKeyService::EXPIRED_KEY_RETENTION_HOURS, (string)$events->first()->command);
  }

  public function test_it_lists_only_the_api_keys_of_the_user_without_any_secret():void {
    $user = $this->createUser();
    $discordUser = $this->createDiscordUser($user);
    $key = app(ApiKeyService::class)->create($user, $discordUser, 'Listed', [ApiKeyScope::TIMESTAMPS_CREATE->value]);
    $user->createToken('Not an API key');
    $other = $this->createUser('Other');
    app(ApiKeyService::class)->create($other, $this->createDiscordUser($other), 'Not mine', [ApiKeyScope::SETTINGS_READ->value]);

    $this->actingAs($user)->get($this->apiPageUri())->assertInertia(fn(Assert $page) => $page
      ->has('apiKeys', 1)
      ->where('apiKeys.0.id', (string)$key->accessToken->getKey())
      ->where('apiKeys.0.name', 'Listed')
      ->where('apiKeys.0.discordUserId', (string)$discordUser->id)
      ->where('apiKeys.0.scopes', ['timestamps:create'])
      ->has('apiKeys.0.createdAt')
      ->missing('apiKeys.0.token')
      ->where('apiKeyScopes', ApiKeyScope::values())
      ->where('maxApiKeys', ApiKeyService::MAX_KEYS_PER_USER)
    );
  }

  public function test_it_revokes_a_key_of_the_user():void {
    $user = $this->createUser();
    $key = app(ApiKeyService::class)->create($user, $this->createDiscordUser($user), 'Doomed', [ApiKeyScope::SETTINGS_READ->value]);

    $this->actingAs($user)->delete('/api-keys/'.$key->accessToken->getKey())->assertRedirect($this->apiPageUri());

    $this->assertNull(app(ApiKeyService::class)->validate($key->plainTextToken));
    $this->assertSame(0, $user->tokens()->count());
  }

  public function test_it_will_not_revoke_the_key_of_someone_else_or_a_token_that_is_not_an_api_key():void {
    $owner = $this->createUser('Owner');
    $key = app(ApiKeyService::class)->create($owner, $this->createDiscordUser($owner), 'Safe', [ApiKeyScope::SETTINGS_READ->value]);
    $plain = $owner->createToken('Not an API key');
    $attacker = $this->createUser('Attacker');

    $this->actingAs($attacker)->delete('/api-keys/'.$key->accessToken->getKey())->assertNotFound();
    $this->actingAs($owner)->delete('/api-keys/'.$plain->accessToken->getKey())->assertNotFound();
    $this->assertSame(2, $owner->tokens()->count());
  }
}
