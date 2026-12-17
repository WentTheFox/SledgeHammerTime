<?php

namespace Tests\Feature;

use App\Http\Controllers\AuthController;
use App\Models\GithubContributor;
use App\Models\GithubUser;
use App\Models\User;
use App\Services\Github\GithubContributorsService;
use Illuminate\Foundation\Testing\DatabaseTransactions;
use Illuminate\Support\Facades\Http;
use Laravel\Socialite\Facades\Socialite;
use Laravel\Socialite\Two\AbstractProvider;
use Laravel\Socialite\Two\User as SocialiteUser;
use Mockery;
use Tests\Support\CreatesApiFixtures;
use Tests\TestCase;

class GithubAccountLinkingTest extends TestCase {
  use DatabaseTransactions, CreatesApiFixtures;

  private const int ID = 65928584;

  protected function setUp():void {
    parent::setUp();
    if (!config('auth.login_enabled')){
      $this->markTestSkipped('Login is disabled, the OAuth routes are not registered');
    }
    // Error pages would otherwise ask the SSR server to render them
    config(['inertia.ssr.enabled' => false]);
    Http::preventStrayRequests();
    GithubUser::query()->delete();
    GithubContributor::query()->delete();
  }

  protected function tearDown():void {
    Mockery::close();
    parent::tearDown();
  }

  private function fakeAccount():void {
    $driver = Mockery::mock(AbstractProvider::class);
    $driver->shouldReceive('redirectUrl')->andReturnSelf();
    $driver->shouldReceive('user')->andReturn((new SocialiteUser())->map(['id' => self::ID, 'nickname' => 'kev-renamed', 'name' => 'Kevin']));
    Socialite::shouldReceive('driver')->with('github')->andReturn($driver);
  }

  /**
   * @return array<string, array{provider: string, user_id: int|string}>
   */
  private static function startedLinking(User $user):array {
    return ['account_link' => ['provider' => 'github', 'user_id' => $user->id]];
  }

  private function contributor():array {
    return app(GithubContributorsService::class)->getContributors()[1];
  }

  public function test_a_linked_account_updates_the_contributor_credits_until_it_is_unlinked():void {
    $user = $this->createUser();
    $this->assertSame('thatkev', $this->contributor()['login']);

    $this->fakeAccount();
    $this->actingAs($user)
      ->withSession(self::startedLinking($user))
      ->get('/oauth/callback-auth/github?code=valid&state=valid')
      ->assertRedirect(route('profile.edit', ['locale' => 'en']));

    $this->assertSame('kev-renamed', $this->contributor()['login']);
    $this->assertSame('Kevin', $this->contributor()['name']);
    $this->assertSame('https://github.com/kev-renamed', $this->contributor()['url']);

    $this->actingAs($user)->delete('/profile/github-users/'.self::ID)->assertRedirect();
    $this->assertSame(0, GithubUser::count());
    $this->assertSame('thatkev', $this->contributor()['login']);
  }

  public function test_nothing_is_linked_unless_linking_was_started_from_the_profile():void {
    $user = $this->createUser();
    $this->fakeAccount();

    $this->actingAs($user)
      ->get('/oauth/callback-auth/github?code=valid&state=valid')
      ->assertSessionHas('inertia.flash_data.'.AuthController::ACCOUNT_LINK_ERROR_FLASH_KEY, AuthController::ACCOUNT_LINK_ERROR_EXPIRED);

    $this->assertSame(0, GithubUser::count());
  }

  public function test_github_is_not_a_way_to_log_in():void {
    $this->get('/oauth/callback/github?code=valid&state=valid')->assertNotFound();

    $this->assertGuest();
  }

  public function test_the_redirect_asks_for_no_scopes():void {
    config(['services.github.client_id' => 'id', 'services.github.client_secret' => 'secret']);
    $user = $this->createUser();

    $response = $this->actingAs($user)
      ->withSession(self::startedLinking($user))
      ->get('/en/oauth/redirect/github')
      ->assertRedirect();

    $location = (string)$response->headers->get('Location');
    $this->assertStringStartsWith('https://github.com/login/oauth/authorize', $location);
    parse_str((string)parse_url($location, PHP_URL_QUERY), $query);
    $this->assertSame('', $query['scope'] ?? '');
  }

  public function test_an_account_of_another_person_cannot_be_taken_or_unlinked():void {
    $owner = $this->createUser('Owner');
    GithubUser::create(['id' => self::ID, 'login' => 'thatkev', 'user_id' => $owner->id]);
    $other = $this->createUser('Other');

    $this->fakeAccount();
    $this->actingAs($other)
      ->withSession(self::startedLinking($other))
      ->get('/oauth/callback-auth/github?code=valid&state=valid')
      ->assertSessionHas('inertia.flash_data.'.AuthController::ACCOUNT_LINK_ERROR_FLASH_KEY, AuthController::ACCOUNT_LINK_ERROR_LINKED_ELSEWHERE);

    $this->actingAs($other)->delete('/profile/github-users/'.self::ID)->assertNotFound();

    $account = GithubUser::findOrFail(self::ID);
    $this->assertSame($owner->id, $account->user_id);
    $this->assertSame('thatkev', $account->login);
  }

  public function test_the_refresh_picks_up_a_new_name():void {
    $user = $this->createUser();
    GithubUser::create(['id' => self::ID, 'login' => 'thatkev', 'user_id' => $user->id]);
    Http::fake([
      'api.github.com/user/'.self::ID => Http::response(['login' => 'kev-again', 'name' => 'Kev']),
      'api.github.com/repos/*' => Http::response([]),
    ]);

    $this->artisan('github:refresh-users')->assertSuccessful();

    $this->assertSame('kev-again', GithubUser::findOrFail(self::ID)->login);
  }
}
