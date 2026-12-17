<?php

namespace App\Services\Github;

use App\Models\GithubUser;
use Illuminate\Database\QueryException;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Log;
use Throwable;

class GithubContributorsService {
  /**
   * Everyone besides the developer who has contributed code, by GitHub user ID. Add new contributors here. The login is what is
   * shown until the person links their GitHub account.
   */
  public const array CONTRIBUTORS = [
    210107275 => 'Jackappleteam',
    65928584 => 'thatkev',
  ];

  /**
   * The contributor credits, with the current name of everyone who linked their account
   *
   * @return list<array{id: int, login: string, name: string|null, url: string, avatarUrl: string}>
   */
  public function getContributors():array {
    try {
      $linked = GithubUser::query()->whereIn('id', array_keys(self::CONTRIBUTORS))->get()->keyBy('id');
    } catch (QueryException) {
      // The credits are an extra and must not take the page down, e.g. where the table's migration has not run (yet)
      $linked = collect();
    }

    $contributors = [];
    foreach (self::CONTRIBUTORS as $id => $login){
      $contributors[] = $linked->get($id)?->mapToUiInfo() ?? GithubUser::uiInfo($id, $login, null);
    }

    return $contributors;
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
