<?php

namespace App\Http\Controllers;

use App\Http\Requests\ProfileUpdateRequest;
use App\Jobs\RefreshCrowdinUserInfo;
use App\Jobs\RefreshDiscordUserInfo;
use App\Models\CrowdinUser;
use App\Models\DiscordUser;
use App\Models\GithubUser;
use App\Models\Settings;
use App\Models\Translator;
use App\Models\User;
use App\Services\Discord\DiscordApiService;
use App\Services\Discord\DiscordUserService;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\App;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Redirect;
use Inertia\Inertia;
use Inertia\Response;
use Throwable;

class ProfileController extends Controller {
  /**
   * Display the user's profile form.
   */
  public function edit(Request $request):Response {
    $discordUsers = [];
    $crowdinUsers = [];
    $githubUsers = [];
    $authUser = Auth::user();
    if ($authUser){
      $discordUsers = $authUser->discordUsers()->get()->map(function (DiscordUser $du) {
        $result = $du->mapToUiInfo();
        if ($du->updated_at->addHours(1)->isPast()){
          $result['staleAt'] = now();
          RefreshDiscordUserInfo::dispatch($du->id);
        }

        return $result;
      });
      $crowdinUsers = self::getCrowdinUsersForAuthUser($authUser);
      $githubUsers = $authUser->githubUsers()->get()->map(fn(GithubUser $gu) => $gu->mapToUiInfo());
    }

    return Inertia::render('Profile/IndexComponent', [
      'discordUsers' => $discordUsers,
      'crowdinUsers' => $crowdinUsers,
      'githubUsers' => $githubUsers,
      'githubLinkingEnabled' => config('services.github.client_id') && config('services.github.client_secret'),
    ]);
  }

  /**
   * @param User $authUser
   *
   * @return list<mixed>
   */
  static function getCrowdinUsersForAuthUser(User $authUser):array {
    $crowdinProjectId = config('services.crowdin.project_id');

    return $authUser->crowdinUsers()->with(['translators', 'creditOverrides', 'creditOverrideProposals'])->get()->map(function (CrowdinUser $cu) use ($crowdinProjectId) {
      $result = $cu->mapToUiInfo();
      if ($cu->updated_at->addHours(1)->isPast()){
        $result['staleAt'] = now();
        RefreshCrowdinUserInfo::dispatch((string)$cu->id);
      }

      $overridesByLang = $cu->creditOverrides->keyBy('language_code');
      $proposalsByLang = $cu->creditOverrideProposals->keyBy('language_code');

      $result['translators'] = $cu->translators
        ->groupBy('language_code')
        ->map(fn($group) => $group->firstWhere('project_id', $crowdinProjectId) ?? $group->first())
        ->values()
        ->map(function (Translator $t) use ($overridesByLang, $proposalsByLang) {
          return array_merge($t->mapToUiInfo(), [
            'override' => $overridesByLang->get($t->language_code)?->mapToUiInfo(),
            'proposal' => $proposalsByLang->get($t->language_code)?->mapToUiInfo(),
          ]);
        });

      return $result;
    })->toArray();
  }

  /**
   * Update the user's profile information.
   */
  public function update(ProfileUpdateRequest $request):RedirectResponse {
    $request->user()->fill($request->validated());

    $request->user()->save();

    return Redirect::route('profile.edit', ['locale' => App::getLocale()]);
  }

  /**
   * Unlink one of the user's Discord accounts from their HammerTime account. The account row (and the bot settings
   * stored against it) is kept, it just no longer belongs to this user, so it can be linked to another HammerTime
   * account. Its OAuth tokens are cleared and revoked with Discord either way: linking it again re-authorizes here.
   * The last linked Discord account cannot be unlinked: it is what the user logs in with, and unlinking it
   * would make the next Discord login create a brand new HammerTime account instead of logging back into this one.
   */
  public function destroyDiscordUser(Request $request, string $discordUserId):RedirectResponse {
    $user = $request->user();
    $discordUser = $user->discordUsers()->findOrFail($discordUserId);
    if ($user->discordUsers()->count() <= 1){
      abort(403);
    }
    $this->revokeDiscordToken($discordUser);
    $discordUser->update([
      'user_id' => null,
      'access_token' => null,
      'refresh_token' => null,
      'scopes' => null,
      'token_expires' => null,
    ]);

    return Redirect::route('profile.edit', ['locale' => App::getLocale()]);
  }

  /**
   * Unlink one of the user's Crowdin accounts from their HammerTime account. As with Discord accounts, the row is
   * kept (with its translation credit overrides), it just no longer belongs to this user, and its OAuth tokens are
   * cleared: linking it again re-authorizes here.
   */
  public function destroyCrowdinUser(Request $request, string $crowdinUserId):RedirectResponse {
    $crowdinUser = $request->user()->crowdinUsers()->findOrFail($crowdinUserId);
    $crowdinUser->update([
      'user_id' => null,
      'access_token' => null,
      'refresh_token' => null,
      'scopes' => null,
      'token_expires' => null,
    ]);

    return Redirect::route('profile.edit', ['locale' => App::getLocale()]);
  }

  /**
   * Unlink one of the user's GitHub accounts. Nothing is kept: no token is stored, and the contributor credits fall back to
   * the built-in list.
   */
  public function destroyGithubUser(Request $request, string $githubUserId):RedirectResponse {
    $request->user()->githubUsers()->findOrFail($githubUserId)->delete();

    return Redirect::route('profile.edit', ['locale' => App::getLocale()]);
  }

  /**
   * Revokes a Discord account's OAuth token with Discord, best effort. The token is cleared locally regardless,
   * and a failed or impossible revocation (no token, no client credentials configured, Discord unreachable) must
   * not block unlinking or deleting the local account. The token itself is never logged.
   */
  private function revokeDiscordToken(DiscordUser $discordUser):void {
    $token = $discordUser->refresh_token ?? $discordUser->access_token;
    if (!$token || !config('services.discord.client_id') || !config('services.discord.client_secret')){
      return;
    }
    try {
      app(DiscordApiService::class)->revokeOAuthToken($token, $discordUser->refresh_token ? 'refresh_token' : 'access_token');
    } catch (Throwable) {
      // Best effort only, see above
    }
  }

  /**
   * Delete the user's account.
   *
   * Crowdin accounts and credit overrides are removed by their foreign keys, except Crowdin accounts with translation
   * credits: those are public and not tied to the website account, so they are only unlinked. API keys (a polymorphic relation), the
   * link to Discord accounts (no foreign key) and those accounts' bot settings are not, so those are cleaned up here.
   * The Discord accounts themselves stay, unlinked and without their OAuth tokens (revoked with Discord where
   * possible) and without their settings: the Discord app keeps using the accounts, at their defaults.
   */
  public function destroy(Request $request):RedirectResponse {
    /** @var User $user */
    $user = $request->user();

    $discordUsers = $user->discordUsers()->get();
    foreach ($discordUsers as $discordUser){
      $this->revokeDiscordToken($discordUser);
      app(DiscordUserService::class)->clearSettingsCache($discordUser);
    }

    Auth::logout();

    DB::transaction(function () use ($user, $discordUsers) {
      $user->tokens()->delete();
      Settings::whereIn('discord_user_id', $discordUsers->modelKeys())->delete();
      $user->discordUsers()->update([
        'user_id' => null,
        'access_token' => null,
        'refresh_token' => null,
        'scopes' => null,
        'token_expires' => null,
      ]);
      $user->crowdinUsers()->whereHas('translators')->update([
        'user_id' => null,
        'access_token' => null,
        'refresh_token' => null,
        'scopes' => null,
        'token_expires' => null,
      ]);
      $user->delete();
    });

    $request->session()->invalidate();
    $request->session()->regenerateToken();

    return Redirect::to('/');
  }
}
