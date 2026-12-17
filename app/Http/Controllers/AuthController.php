<?php

namespace App\Http\Controllers;

use App\Enums\SocialProvider;
use App\Http\Requests\BotLoginRequest;
use App\Http\Requests\OauthProviderRequest;
use App\Models\CrowdinUser;
use App\Models\DiscordUser;
use App\Models\GithubUser;
use App\Models\User;
use App\Providers\RouteServiceProvider;
use Carbon\Carbon;
use Illuminate\Database\QueryException;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\App;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;
use Inertia\Inertia;
use Laravel\Socialite\Contracts\Provider as ProviderContract;
use Laravel\Socialite\Contracts\User as SocialiteUser;
use Laravel\Socialite\Facades\Socialite;
use Laravel\Socialite\Two\InvalidStateException;
use RuntimeException;
use SocialiteProviders\Discord\Provider;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Exception\NotFoundHttpException;
use Symfony\Component\HttpFoundation\Response as SymfonyResponse;

class AuthController extends Controller {
  protected const string LOGIN_LOCALE_SESSION_KEY = 'login_locale';

  /**
   * Who asked to link an account of which provider. Without it anyone who could get a person to open a link could have an
   * account attached to whichever session that person's browser happens to hold.
   */
  protected const string ACCOUNT_LINK_SESSION_KEY = 'account_link';

  /**
   * Flashed to the profile page when linking an account did not happen, the value says why
   */
  public const string ACCOUNT_LINK_ERROR_FLASH_KEY = 'accountLinkError';
  public const string ACCOUNT_LINK_ERROR_EXPIRED = 'expired';
  public const string ACCOUNT_LINK_ERROR_LINKED_ELSEWHERE = 'linkedElsewhere';

  private static function wasLinkingStarted(mixed $intent, string $provider, User $user):bool {
    return $intent === ['provider' => $provider, 'user_id' => $user->id];
  }

  /**
   * Starts linking another account. It is a POST, so that only the site's own pages can send it.
   */
  public function startLinking(OauthProviderRequest $request):Response {
    /** @var User $user */
    $user = Auth::user();
    $provider = $request->validated()['provider'];

    $locale = $request->query('locale');
    $locale = is_string($locale) && array_key_exists($locale, config('languages.ui_locale_map')) ? $locale : self::toUrlLocale(App::getLocale());

    session()->put(self::ACCOUNT_LINK_SESSION_KEY, ['provider' => $provider, 'user_id' => $user->id]);
    session()->put(self::LOGIN_LOCALE_SESSION_KEY, $locale);

    return Inertia::location(route('oauthRedirect', ['locale' => $locale, 'provider' => $provider]));
  }

  private static function createRedirectUrl(string $provider):string {
    $baseUrl = config('app.url');
    $callback_path = Auth::check() ? 'callback-auth' : 'callback';

    return "$baseUrl/oauth/$callback_path/$provider";
  }

  /**
   * Runs $callback, re-throwing any database error without its query bindings. The upserts below
   * write OAuth access/refresh tokens, and a QueryException's message embeds the full SQL with every
   * bound value - so any failure there (a read-only DB role, a constraint violation, ...) would
   * otherwise put live tokens straight into laravel.log and anywhere else exceptions get reported.
   * The original exception is deliberately not chained as `previous` either, since the logger
   * prints previous exceptions' messages too; only the first line of the driver's error is kept,
   * as Postgres' DETAIL lines can quote column values as well.
   *
   * @template T
   * @param callable(): T $callback
   * @return T
   */
  private static function withoutLoggingQueryBindings(callable $callback):mixed {
    try {
      return $callback();
    } catch (QueryException $e) {
      $driverError = strtok($e->errorInfo[2] ?? '', "\n") ?: 'unknown error';
      throw new RuntimeException("Failed to save login data (SQLSTATE {$e->getCode()}: $driverError), query: {$e->getSql()}");
    }
  }

  private static function createSocialiteDriver(string $provider):ProviderContract {
    /** @var Provider $driver */
    $driver = Socialite::driver($provider);
    // Not stateless: Socialite puts a random `state` in the session when it sends the visitor to the provider, and only accepts
    // a callback carrying the same value. Without it, a callback URL with someone else's code could be opened by anyone (a link
    // or an image is enough), which would log them in as, or link to their account, the provider account that code belongs to.
    return $driver->redirectUrl(self::createRedirectUrl($provider));
  }

  /**
   * The provider's user for this callback, null when the callback was not started by this visitor (no or a different `state`)
   * or is being opened a second time
   */
  private static function getCallbackUser(ProviderContract $driver):?SocialiteUser {
    try {
      return $driver->user();
    } catch (InvalidStateException) {
      return null;
    }
  }

  /**
   * Back to the profile page with the reason linking did not happen. Straight to the URL locale (en-GB, not en_GB): a redirect to
   * the app locale gets redirected again, which would use up the flashed reason before the page that shows it is rendered.
   */
  private function accountLinkFailed(string $reason, string $locale):RedirectResponse {
    Inertia::flash(self::ACCOUNT_LINK_ERROR_FLASH_KEY, $reason);

    return redirect()->route('profile.edit', ['locale' => self::toUrlLocale($locale)]);
  }

  /**
   * The locale as it appears in URLs, from either form of it (zh_CN and zh both give zh)
   */
  private static function toUrlLocale(string $locale):string {
    $locale = config('languages.locale_route_alias')[$locale] ?? $locale;
    if (array_key_exists($locale, config('languages.ui_locale_map'))){
      return $locale;
    }
    $urlLocale = array_search($locale, config('languages.ui_locale_map'), true);

    return $urlLocale === false ? $locale : $urlLocale;
  }

  public function redirect(OauthProviderRequest $request): \Symfony\Component\HttpFoundation\RedirectResponse {
    $validated = $request->validated();
    /** @var User|null $user */
    $user = Auth::user();
    $isLinking = $user !== null || $validated['provider'] !== SocialProvider::Discord->value;
    if ($isLinking && ($user === null || !self::wasLinkingStarted(session(self::ACCOUNT_LINK_SESSION_KEY), $validated['provider'], $user))){
      return redirect()->route('profile.edit', ['locale' => self::toUrlLocale(App::getLocale())]);
    }

    $driver = self::createSocialiteDriver($validated['provider']);
    // Overwrites the scopes of the socialite provider, null keeps them
    $scopes = match ($validated['provider']) {
      // We do not need nor want user e-mails
      SocialProvider::Discord->value => ['identify'],
      // A token without any scopes can read the public profile, which is all that is shown
      SocialProvider::Github->value => [],
      SocialProvider::Crowdin->value => null,
      default => throw new NotFoundHttpException(),
    };
    if ($scopes !== null){
      $driver->setScopes($scopes);
    }

    return $driver->redirect();
  }

  public function callbackGuest(OauthProviderRequest $request):RedirectResponse {
    $validated = $request->validated();
    if ($validated['provider'] === SocialProvider::Github->value){
      // Only ever linked to someone who is logged in already, never a way to log in
      abort(404);
    }
    $driver = self::createSocialiteDriver($validated['provider']);
    $data = self::getCallbackUser($driver);
    if ($data === null){
      // Not a login this visitor started, they can start one from the site
      $login_locale = session()->pull(self::LOGIN_LOCALE_SESSION_KEY);

      return redirect(RouteServiceProvider::HOME.($login_locale ?? ''));
    }
    if ($validated['provider'] !== SocialProvider::Discord->value){
      abort(500, "Validated provider {$validated['provider']} does not match expectations");
    }

    $discord_user = $this->updateOrCreateDiscordUser($data);

    /**
     * @type $user User
     */
    $user = $discord_user->user()->first();
    if (!$user){
      $user = Auth::user();
      if (!$user){
        $user = User::create([
          'name' => $discord_user->public_name,
        ]);
      }
      $discord_user->update(['user_id' => $user->id]);
    }

    Auth::login($user);

    $login_locale = session()->pull(self::LOGIN_LOCALE_SESSION_KEY);

    return redirect(RouteServiceProvider::HOME.($login_locale ?? ''));
  }

  public function callbackAuthenticated(OauthProviderRequest $request):RedirectResponse {
    /**
     * @type $user User|null
     */
    $user = Auth::user();
    if (!$user){
      abort(403, "User is not logged in");
    }

    $validated = $request->validated();
    $login_locale = session()->pull(self::LOGIN_LOCALE_SESSION_KEY) ?? App::getLocale();
    if (!self::wasLinkingStarted(session()->pull(self::ACCOUNT_LINK_SESSION_KEY), $validated['provider'], $user)){
      return $this->accountLinkFailed(self::ACCOUNT_LINK_ERROR_EXPIRED, $login_locale);
    }

    $driver = self::createSocialiteDriver($validated['provider']);
    $data = self::getCallbackUser($driver);
    if ($data === null){
      return $this->accountLinkFailed(self::ACCOUNT_LINK_ERROR_EXPIRED, $login_locale);
    }

    switch ($validated['provider']){
      case SocialProvider::Discord->value:
        // An account linked to another HammerTime user stays there: moving it would take it away from that user without asking
        if (self::isLinkedToAnotherUser(DiscordUser::find($data->getId()), $user)){
          return $this->accountLinkFailed(self::ACCOUNT_LINK_ERROR_LINKED_ELSEWHERE, $login_locale);
        }
        $discord_user = $this->updateOrCreateDiscordUser($data);
        $discord_user->update(['user_id' => $user->id]);
      break;
      case SocialProvider::Crowdin->value:
        if (self::isLinkedToAnotherUser(CrowdinUser::find($data->getId()), $user)){
          return $this->accountLinkFailed(self::ACCOUNT_LINK_ERROR_LINKED_ELSEWHERE, $login_locale);
        }
        $this->updateOrCreateCrowdinUser($data, $user);
      break;
      case SocialProvider::Github->value:
        if (self::isLinkedToAnotherUser(GithubUser::find($data->getId()), $user)){
          return $this->accountLinkFailed(self::ACCOUNT_LINK_ERROR_LINKED_ELSEWHERE, $login_locale);
        }
        GithubUser::updateOrCreate(['id' => $data->getId()], [
          'login' => $data->getNickname(),
          'name' => $data->getName(),
          'user_id' => $user->id,
        ]);
      break;
      default:
        abort(500, "Validated provider {$validated['provider']} does not match expectations");
    }

    return redirect()->route('profile.edit', ['locale' => self::toUrlLocale($login_locale)]);
  }

  private static function isLinkedToAnotherUser(DiscordUser|CrowdinUser|GithubUser|null $account, User $user):bool {
    // A user_id pointing at a HammerTime account that no longer exists (its owner was deleted, which does not touch
    // discord_users rows) does not block linking either: there is nobody left to take the account away from
    return $account !== null && $account->user_id !== null && $account->user_id !== $user->id && $account->user()->exists();
  }

  protected function updateOrCreateDiscordUser(SocialiteUser $data): DiscordUser {
    /**
     * @var DiscordUser $result
     */
    $result = self::withoutLoggingQueryBindings(fn() => DiscordUser::updateOrCreate([
      'id' => $data->getId(),
    ], [
      'id' => $data->getId(),
      'name' => $data->user['username'],
      'display_name' => $data->user['global_name'] ?? null,
      'discriminator' => $data->user['discriminator'],
      'avatar' => $data->user['avatar'],
      'access_token' => $data->token,
      'refresh_token' => $data->refreshToken,
      'scopes' => $data->accessTokenResponseBody['scope'],
      'token_expires' => (new Carbon())->add('seconds', $data->expiresIn),
    ]));

    return $result;
  }

  protected function updateOrCreateCrowdinUser(SocialiteUser $data, User $user): CrowdinUser {
    $username = $data->getName();
    $fullName = $data->getNickname();
    $crowdinUser = self::withoutLoggingQueryBindings(fn() => CrowdinUser::updateOrCreate([
      'id' => $data->getId(),
    ], [
      'id' => $data->getId(),
      'username' => $username,
      'full_name' => $fullName === $username ? null : $fullName,
      'avatar_url' => $data->getAvatar(),
      'access_token' => $data->token,
      'refresh_token' => $data->refreshToken,
      'scopes' => $data->accessTokenResponseBody['scope'] ?? null,
      'token_expires' => (new Carbon())->add('seconds', $data->expiresIn),
      'user_id' => $user->id,
    ]));
    // Credits hidden from an account that has since been deleted get their setting back, so they can be unhidden
    foreach ($crowdinUser->translators()->where('hide', true)->pluck('language_code')->unique() as $languageCode){
      $crowdinUser->creditOverrides()->firstOrCreate(['language_code' => $languageCode], ['created_by' => $user->id, 'hide' => true]);
    }

    return $crowdinUser;
  }

  public function login(Request $request):RedirectResponse {
    $locale = $request->route('locale') ?? App::getLocale();
    $possible_locales = [
      ...config('languages.supported_locales'),
      ...array_keys(config('languages.locale_route_alias')),
    ];
    if (in_array($locale, $possible_locales, true)){
      session()->put(self::LOGIN_LOCALE_SESSION_KEY, $locale);
    }

    return redirect("/$locale/oauth/redirect/discord");
  }

  /**
   * Destroy an authenticated session.
   */
  public function logout(Request $request):SymfonyResponse {
    Auth::guard('web')->logout();

    $request->session()->invalidate();

    $request->session()->regenerateToken();

    // A full page load: an Inertia visit that lands on the same page keeps its components, and with them the user they show
    return Inertia::location('/');
  }

  /**
   * Asks before a bot link logs anyone in: the link works for whoever opens it, and it may have come from someone else
   */
  public function confirmBotLogin(BotLoginRequest $request): Response {
    if (!$request->hasValidSignature()){
      abort(401);
    }

    $data = $request->validated();
    $locale = (string)$request->route('locale');
    $locale = config('languages.locale_route_alias')[$locale] ?? $locale;
    $appLocale = config('languages.ui_locale_map')[$locale] ?? config('app.fallback_locale');

    return response()
      ->view('auth.bot-login', ['locale' => $appLocale, 'name' => $data['display_name'] ?? $data['name']])
      ->header('Cache-Control', 'no-store');
  }

  public function botLogin(BotLoginRequest $request): Response {
    if (!$request->hasValidSignature()){
      abort(401);
    }
    // A link logs in once. The key outlives the link.
    if (!Cache::add('bot-login-used-'.hash('sha256', (string)$request->query('signature')), true, now()->addMinutes(10))){
      abort(401);
    }

    $discordUserId = $request->route('discordUserId');
    $locale = $request->route('locale');
    $data = $request->validated();

    /** @var ?User $user */
    $user = self::withoutLoggingQueryBindings(fn() => DB::transaction(function () use ($discordUserId, $data) {
      $discordUser = DiscordUser::updateOrCreate(['id' => $discordUserId], $data);

      /** @var ?User $user */
      $user = $discordUser->user()->first();
      if (!$user){
        $user = $discordUser->user()->create([
          'name' => $discordUser->public_name,
        ]);
        $discordUser->update(['user_id' => $user->id]);
      }

      return $user;
    }));

    if (!$user){
      return response(status: 500);
    }

    Auth::login($user);

    $locale_route_alias = config('languages.locale_route_alias');
    if (array_key_exists($locale, $locale_route_alias)){
      $locale = $locale_route_alias[$locale];
    }

    return redirect()->route('settings', ['locale' => $locale]);
  }

  public function userInfo(Request $request): JsonResponse {
    $requestUser = $request->user();
    if (!$requestUser){
      abort(401);
    }
    return response()->json($requestUser->mapToUiInfo());
  }
}
