<?php

namespace App\Http\Controllers;

use App\Http\Requests\ProfileUpdateRequest;
use App\Jobs\RefreshCrowdinUserInfo;
use App\Jobs\RefreshDiscordUserInfo;
use App\Models\CrowdinUser;
use App\Models\DiscordUser;
use App\Models\Translator;
use App\Models\User;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\App;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Redirect;
use Inertia\Inertia;
use Inertia\Response;

class ProfileController extends Controller {
  /**
   * Display the user's profile form.
   */
  public function edit(Request $request):Response {
    $discordUsers = [];
    $crowdinUsers = [];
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
    }

    return Inertia::render('Profile/IndexComponent', [
      'discordUsers' => $discordUsers,
      'crowdinUsers' => $crowdinUsers,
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
   * account. The last linked Discord account cannot be unlinked: it is what the user logs in with, and unlinking it
   * would make the next Discord login create a brand new HammerTime account instead of logging back into this one.
   */
  public function destroyDiscordUser(Request $request, string $discordUserId):RedirectResponse {
    $user = $request->user();
    $discordUser = $user->discordUsers()->findOrFail($discordUserId);
    if ($user->discordUsers()->count() <= 1){
      abort(403);
    }
    $discordUser->update(['user_id' => null]);

    return Redirect::route('profile.edit', ['locale' => App::getLocale()]);
  }

  /**
   * Unlink one of the user's Crowdin accounts from their HammerTime account. As with Discord accounts, the row is
   * kept (with its translation credit overrides), it just no longer belongs to this user.
   */
  public function destroyCrowdinUser(Request $request, string $crowdinUserId):RedirectResponse {
    $crowdinUser = $request->user()->crowdinUsers()->findOrFail($crowdinUserId);
    $crowdinUser->update(['user_id' => null]);

    return Redirect::route('profile.edit', ['locale' => App::getLocale()]);
  }

  /**
   * Delete the user's account.
   *
   * Crowdin accounts and credit overrides are removed by their foreign keys. API keys (a polymorphic relation) and the
   * link to Discord accounts (no foreign key) are not, so those are cleaned up here.
   * The Discord accounts themselves stay, unlinked and without their OAuth tokens: the Discord app keeps using
   * their settings, which belong to the Discord account rather than to the website account.
   */
  public function destroy(Request $request):RedirectResponse {
    /** @var User $user */
    $user = $request->user();

    Auth::logout();

    DB::transaction(function () use ($user) {
      $user->tokens()->delete();
      $user->discordUsers()->update([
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
