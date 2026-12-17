<?php

namespace Tests\Feature;

use App\Models\GithubContributor;
use App\Models\GithubUser;
use App\Services\Github\GithubContributorsService;
use Illuminate\Foundation\Testing\DatabaseTransactions;
use Illuminate\Http\Client\RequestException;
use Illuminate\Support\Facades\Http;
use Tests\TestCase;

class GithubContributorsTest extends TestCase {
  use DatabaseTransactions;

  protected function setUp():void {
    parent::setUp();
    Http::preventStrayRequests();
    GithubUser::query()->delete();
    GithubContributor::query()->delete();
  }

  /**
   * @return array{id: int, login: string, type: string, contributions: int}
   */
  private static function person(int $id, string $login, string $type, int $contributions):array {
    return compact('id', 'login', 'type', 'contributions');
  }

  /**
   * @return list<array{id: int, login: string, type: string, contributions: int}>
   */
  private static function repository():array {
    return [
      self::person(81610442, 'WentTheFox', 'User', 6832),
      self::person(58779643, 'crowdin-bot', 'User', 27),
      self::person(49699333, 'dependabot[bot]', 'Bot', 25),
      self::person(210107275, 'Jackappleteam', 'User', 8),
      self::person(81847, 'claude', 'User', 1),
      self::person(65928584, 'thatkev', 'User', 1),
      self::person(424242, 'newcomer', 'User', 3),
    ];
  }

  /**
   * @return list<string>
   */
  private function credited():array {
    return array_column(app(GithubContributorsService::class)->getContributors(), 'login');
  }

  public function test_the_sync_credits_people_with_merged_commits():void {
    $this->assertSame(['Jackappleteam', 'thatkev'], $this->credited());

    Http::fake(['api.github.com/repos/*' => Http::response(self::repository())]);
    $this->artisan('github:refresh-users')->assertSuccessful();

    $this->assertSame(['Jackappleteam', 'newcomer', 'thatkev'], $this->credited());
  }

  public function test_the_credits_stay_as_they_were_when_github_fails():void {
    Http::fake(['api.github.com/repos/*' => Http::sequence()
      ->push(self::repository())
      ->push(null, 503)
      ->push([])]);
    $service = app(GithubContributorsService::class);
    $service->refreshContributors();

    try {
      $service->refreshContributors();
      $this->fail('A failed request is reported');
    } catch (RequestException) {
    }
    $this->assertSame(0, $service->refreshContributors());

    $this->assertSame(['Jackappleteam', 'newcomer', 'thatkev'], $this->credited());
  }

  public function test_people_who_opted_out_are_left_out():void {
    config(['services.github.contributors_exclude' => 'ThatKev, 424242']);
    $this->assertSame(['Jackappleteam'], $this->credited());

    Http::fake(['api.github.com/repos/*' => Http::response(self::repository())]);
    $this->artisan('github:refresh-users')->assertSuccessful();

    $this->assertSame(['Jackappleteam'], $this->credited());
  }
}
