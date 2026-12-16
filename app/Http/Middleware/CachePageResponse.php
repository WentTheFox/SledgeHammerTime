<?php

namespace App\Http\Middleware;

use App\Enums\RouteName;
use App\Services\LocalSettingsService;
use Closure;
use Illuminate\Http\Request;
use Illuminate\Support\Carbon;
use Illuminate\Support\Facades\App;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Config;
use Symfony\Component\HttpFoundation\Response;

class CachePageResponse {
  private const CACHE_TTL_SECONDS = 86400;

  /**
   * Cached HTML embeds the hashed asset URLs of the build that rendered it, and a deploy replaces those files, so the cache must be
   * emptied on every deploy: the cluster runs `php artisan app:clear-page-cache` as a PostSync hook after each sync. Bumping
   * APP_PAGE_CACHE_VERSION invalidates everything by hand, e.g. when that hook failed.
   */
  /**
   * @var array<RouteName>
   */
  public const ENABLED_ROUTES = [
    RouteName::HOME,
    RouteName::BOT_INFO,
    RouteName::LEGAL,
    RouteName::ANALYTICS,
  ];

  public static function cacheKey(RouteName $routeName, string $locale, ?string $theme): string {
    $version = Config::get('app.page_cache.version', 0);
    return "page-html-{$routeName->value}-{$locale}-{$theme}-v$version";
  }

  /**
   * Forget all locale variants of a cached page.
   * Call this whenever the underlying data for a page changes.
   */
  public static function forgetPage(RouteName $routeName): int {
    $count = 0;
    foreach (Config::get('languages.ui_locale_map', []) as $locale) {
      $count++;
      foreach(LocalSettingsService::THEMES as $theme) {
        Cache::forget(static::cacheKey($routeName, $locale, $theme));
      }
    }
    return $count;
  }

  /**
   * Returns true only when the response is a complete, valid Inertia SSR page.
   *
   * Inertia's buildSSRBody() emits:
   *   <script data-page="{id}" type="application/json">{page JSON}</script>
   *   <div data-server-rendered="true" id="{id}">…rendered HTML…</div>
   *
   * The client-only fallback (SSR server unavailable) omits data-server-rendered
   * and leaves the div empty.  The data-page attribute value is always just the
   * element ID ("app"), not the JSON - the JSON is the script tag's text content.
   *
   * Checks performed:
   * 1. Must be a complete HTML document (DOCTYPE + closing </html>).
   * 2. Must contain data-server-rendered="true" - the sole reliable SSR indicator.
   * 3. The inline page-data script must contain parseable Inertia JSON with a
   *    "component" key; a truncated payload would break client-side hydration.
   * 4. The page data must hold nothing of one visitor. This also runs on cache hits,
   *    so an entry stored before the check existed is evicted instead of served.
   */
  private function isValidPageContent(string|false $content): bool {
    if ($content === false || $content === '') return false;

    if (!str_contains($content, '<!DOCTYPE html') || !str_contains($content, '</html>')) {
      return false;
    }

    // Only present when the SSR server actually rendered the page
    if (!str_contains($content, 'data-server-rendered="true"')) {
      return false;
    }

    // Extract and validate the Inertia page JSON from the inline script tag.
    // Inertia escapes "/" as "\/" in the JSON so "</script>" never appears inside it.
    // Not just the first JSON script: the head can have one of its own, the Discord embed
    if (!preg_match('/<script\b[^>]*\bdata-page="app"[^>]*>(.+?)<\/script>/si', $content, $matches)) {
      return false;
    }

    $pageData = json_decode($matches[1], true);
    return is_array($pageData) && isset($pageData['component']) && $this->isSharedPage($pageData);
  }

  /**
   * Flash data is not a prop, and can hold secrets such as a newly created API key
   *
   * @param array<array-key, mixed> $pageData
   */
  private function isSharedPage(array $pageData):bool {
    $props = is_array($pageData['props'] ?? null) ? $pageData['props'] : [];
    $auth = is_array($props['auth'] ?? null) ? $props['auth'] : [];

    return empty($pageData['flash'])
      && empty($props['errors'])
      && ($props['status'] ?? null) === null
      && ($auth['user'] ?? null) === null;
  }

  /** @return array<string, string> */
  private function cacheHeaders(int $lastModifiedTimestamp): array {
    $lastModifiedFormatted = Carbon::createFromTimestampUTC($lastModifiedTimestamp)
      ->format('D, d M Y H:i:s') . ' GMT';

    return [
      'Cache-Control' => 'public, max-age=0, must-revalidate',
      'Last-Modified' => $lastModifiedFormatted,
    ];
  }

  public function handle(Request $request, Closure $next): Response {
    if (!Config::get('app.page_cache.enabled')) {
      return $next($request);
    }

    // Do not cache unnamed routes
    $routeName = $request->route()->getName();
    if ($routeName === null) {
      return $next($request);
    }
    $knownRouteName = RouteName::tryFrom($routeName);
    if ($knownRouteName === null || !in_array($knownRouteName, self::ENABLED_ROUTES, true)) {
      // Skip caching on unsupported route name
      return $next($request);
    }

    // Only cache responses for requests that match the configured app base URL.
    // Requests arriving via a different host (e.g. a raw server IP) are skipped.
    $appBaseUrl = rtrim(Config::get('app.url', ''), '/');
    if ($appBaseUrl !== '' && !str_starts_with($request->url(), $appBaseUrl)) {
      return $next($request);
    }

    // Inertia SPA navigations send X-Inertia header - serve those fresh so shared
    // props (crowdinData, ziggy, etc.) stay up to date across client-side navigations.
    if ($request->inertia()) {
      return $next($request);
    }

    $locale = App::getLocale();
    $theme = LocalSettingsService::resolveTheme($request);
    $cacheKey = static::cacheKey($knownRouteName, $locale, $theme);

    /** @var array{html: string, last_modified: int}|string|null $cached */
    $cached = Cache::get($cacheKey);

    // Discard legacy cache entries that are plain strings (pre-format migration).
    if (is_string($cached)) {
      Cache::forget($cacheKey);
      $cached = null;
    }

    if ($cached !== null) {
      // Re-validate on every cache hit so corrupt or incomplete entries that
      // somehow passed the write-time check are evicted rather than served.
      if (!$this->isValidPageContent($cached['html'])) {
        Cache::forget($cacheKey);
        return $next($request);
      }

      $lastModified = $cached['last_modified'];
      $headers = $this->cacheHeaders($lastModified);

      $ifModifiedSince = $request->headers->get('If-Modified-Since');
      if ($ifModifiedSince !== null) {
        $ifModifiedSinceTs = strtotime($ifModifiedSince);
        if ($ifModifiedSinceTs !== false && $ifModifiedSinceTs >= $lastModified) {
          return response('', 304, $headers);
        }
      }

      return response($cached['html'], 200, array_merge(
        ['Content-Type' => 'text/html; charset=UTF-8'],
        $headers,
      ));
    }

    $response = $next($request);

    if ($this->canCacheResponse($request, $response)) {
      $lastModified = now()->utc()->timestamp;
      Cache::put($cacheKey, [
        'html' => $response->getContent(),
        'last_modified' => $lastModified,
      ], $this->getCacheTtlSeconds($knownRouteName));

      foreach ($this->cacheHeaders($lastModified) as $name => $value) {
        $response->headers->set($name, $value);
      }
    }

    return $response;
  }

  protected function canCacheResponse(Request $request, Response $response): bool {
    if ($response->getStatusCode() !== 200) {
      return false;
    }

    // A request carrying query parameters may still be served the cached generic page, but whatever it renders must
    // never be stored: the values reach the rendered output through Ziggy's `location` shared prop (route().params),
    // so the next visitor of the plain URL would get that queries baked in.
    // TODO Allow exact query parameters to be cached per-page if one is ever introduced (currently there are none)
    $requestHasQuery = $request->query->count() > 0;

    return !$requestHasQuery && $this->isValidPageContent($response->getContent());
  }

  protected function getCacheTtlSeconds(RouteName $routeName): int {
    return match ($routeName) {
      RouteName::ANALYTICS => config('analytics.cache_ttl_minutes') * 60,
      default => self::CACHE_TTL_SECONDS,
    };
  }
}
