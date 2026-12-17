<?php

namespace App\Services\Github;

use App\Models\GithubContributor;
use App\Models\GithubUser;
use Illuminate\Database\QueryException;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Log;
use Throwable;

class GithubContributorsService {
  private const string CONTRIBUTORS_URL = 'https://api.github.com/repos/WentTheFox/SledgeHammerTime/contributors';

  /**
   * Shown until the first sync with GitHub has run
   */
  private const array INITIAL_CONTRIBUTORS = [
    210107275 => 'Jackappleteam',
    65928584 => 'thatkev',
  ];

  /**
   * The developer, who has a credit of their own, then crowdin-bot and claude, which GitHub reports as ordinary users
   */
  private const array NEVER_CREDITED = [81610442, 58779643, 81847];

  private function isCredited(int $id, string $login):bool {
    if (in_array($id, self::NEVER_CREDITED, true)){
      return false;
    }
    $excluded = preg_split('/[\s,]+/', strtolower((string)config('services.github.contributors_exclude')), -1, PREG_SPLIT_NO_EMPTY) ?: [];

    return !in_array(strtolower($login), $excluded, true) && !in_array((string)$id, $excluded, true);
  }

  /**
   * The contributor credits, with the current name of everyone who linked their account
   *
   * @return list<array{id: int, login: string, name: string|null, url: string, avatarUrl: string}>
   */
  public function getContributors():array {
    // The credits are an extra and must not take the page down, e.g. where the tables' migrations have not run (yet)
    try {
      $people = GithubContributor::query()->orderByDesc('contributions')->orderBy('id')->pluck('login', 'id')->all();
    } catch (QueryException) {
      $people = [];
    }
    if ($people === []){
      $people = self::INITIAL_CONTRIBUTORS;
    }
    $people = array_filter($people, fn(string $login, int $id) => $this->isCredited($id, $login), ARRAY_FILTER_USE_BOTH);

    try {
      $linked = GithubUser::query()->whereIn('id', array_keys($people))->get()->keyBy('id');
    } catch (QueryException) {
      $linked = collect();
    }

    $contributors = [];
    foreach ($people as $id => $login){
      $contributors[] = $linked->get($id)?->mapToUiInfo() ?? GithubUser::uiInfo($id, $login, null);
    }

    return $contributors;
  }

  /**
   * Replaces the stored contributors with who has commits on the repository's default branch. Nothing is changed unless every
   * page could be read and someone is left to credit, so an outage does not empty the credits.
   *
   * @return int How many contributors were found
   */
  public function refreshContributors():int {
    $found = [];
    for ($page = 1; ; $page++){
      $people = Http::withUserAgent('HammerTime')
        ->accept('application/vnd.github+json')
        ->timeout(10)
        ->get(self::CONTRIBUTORS_URL, ['per_page' => 100, 'page' => $page])
        ->throw()
        ->json();
      if (!is_array($people)){
        return 0;
      }
      foreach ($people as $person){
        if (!is_array($person) || !is_int($person['id'] ?? null) || !is_string($person['login'] ?? null) || !is_int($person['contributions'] ?? null)){
          continue;
        }
        if (($person['type'] ?? null) === 'User' && $this->isCredited($person['id'], $person['login'])){
          $found[] = ['id' => $person['id'], 'login' => $person['login'], 'contributions' => $person['contributions']];
        }
      }
      if (count($people) < 100){
        break;
      }
    }
    if ($found === []){
      return 0;
    }

    DB::transaction(function () use ($found) {
      GithubContributor::query()->delete();
      foreach ($found as $person){
        GithubContributor::create($person);
      }
    });

    return count($found);
  }

  /**
   * Asks GitHub for the current login and name of every linked account. One failing account does not stop the others.
   *
   * @return int How many accounts were refreshed
   */
  public function refreshLinkedAccounts():int {
    $refreshed = 0;
    foreach (GithubUser::all() as $account){
      try {
        $user = Http::withUserAgent('HammerTime')
          ->accept('application/vnd.github+json')
          ->timeout(10)
          ->get("https://api.github.com/user/{$account->id}")
          ->throw()
          ->json();
      } catch (Throwable $e) {
        Log::warning("Could not refresh GitHub account {$account->id}: {$e->getMessage()}");
        continue;
      }
      if (!is_array($user) || !is_string($user['login'] ?? null)){
        continue;
      }

      $account->update(['login' => $user['login'], 'name' => $user['name'] ?? null]);
      $refreshed++;
    }

    return $refreshed;
  }
}
