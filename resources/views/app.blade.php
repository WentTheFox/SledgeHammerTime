@php
  use App\Services\LocalSettingsService;
  use Inertia\Ssr\SsrState;

  $theme = null;
  try {
    $theme = LocalSettingsService::resolveTheme();
  } catch (Throwable $e) {
    \Illuminate\Support\Facades\Log::warning('Failed to resolve theme from session cookie server-side', [
      'error' => $e,
    ]);
  }
@endphp
  <!DOCTYPE html>
<html
  lang="{{ str_replace('_', '-', app()->getLocale()) }}"
  dir="ltr"
  @if($theme !== null)style="color-scheme: {{$theme}};" data-theme="{{ $theme }}"@endif>
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta http-equiv="X-UA-Compatible" content="IE=edge" />
  <meta name="format-detection" content="telephone=no" />
  <meta name="theme-color" content="#5865F2" />
  <meta name="color-scheme" content="light dark" />
  <meta name="keywords" content="discord,chat,formatting,timestamps,date,markdown" />
  <meta name="description" content="{{ __('global.seoDescription') }}">

  <link rel="icon" href="/logos/logo.png" />

  @php
    $routeName = Illuminate\Support\Facades\Route::currentRouteName();
    $fallbackLocale = App::getFallbackLocale();
    $appName = config('app.name', 'Laravel');
    // Versioned so Discord and browsers pick up a regenerated social image instead of serving their cached copy
    $socialImageUrl = config('app.url').'/logos/social.png?v=2';
  @endphp

  @if(!empty($routeName))
    <link rel="canonical" href="{{ url()->current() }}">
    @foreach(Config::get('languages.supported_locales') as $supportedLocale)
      @php
        try {
          $href = Route($routeName, ['locale' => $supportedLocale]);
        } catch (Throwable $e) {
          // Skip loop entirely if URL creation fails
          break;
        }
      @endphp
      <link rel="alternate" hreflang="{{ $supportedLocale }}" href="{{ $href }}" />
      @if ($supportedLocale === $fallbackLocale)
        <link rel="alternate" hreflang="x-default" href="{{ $href }}" />
      @endif
    @endforeach
  @endif

  <x-inertia::head>
    <title data-inertia>{{ $appName }}</title>
  </x-inertia::head>

  <meta property="og:title" content="{{ $appName }}">
  <meta property="og:description" content="{{ __('global.seoDescription') }}">
  <meta property="og:image" content="{{ $socialImageUrl }}">
  <meta property="og:type" content="website">
  <meta property="og:url" content="{{ url()->current() }}">
  <meta property="og:image:width" content="1200">
  <meta property="og:image:height" content="630">
  <meta property="og:locale" content="{{ App::getLocale() }}">
  <meta property="og:site_name" content="HammerTime">

  @if(!empty($routeName))
    @php
      $componentEmbedService = new App\Services\DiscordComponentEmbedService();
      // Buttons under the banner: the timestamp picker, the API page, and adding the Discord app. The
      // non-locale URLs redirect to the visitor's language, like the picker's root URL does.
      $componentEmbedButtons = [
        ['label' => __('global.notFound.suggestions.picker'), 'url' => url('/')],
        ['label' => __('global.nav.api'), 'url' => url('/api')],
        ['label' => __('botInfo.heading'), 'url' => url('/add-bot')],
      ];
      try {
        $componentEmbed = $componentEmbedService->serialize($componentEmbedService->build(
          siteName: parse_url(config('app.url'), PHP_URL_HOST) ?: $appName,
          title: $appName,
          description: __('global.seoDescription'),
          url: url()->current(),
          imageUrl: $socialImageUrl,
          buttons: $componentEmbedButtons,
        ));
      } catch (Throwable $e) {
        $componentEmbed = null;
        \Illuminate\Support\Facades\Log::warning('Failed to build the Discord component embed', [
          'error' => $e,
        ]);
      }
    @endphp
    @if($componentEmbed !== null)
      {{-- Discord Component Embed (Components V2 link preview), the Open Graph tags above are the fallback --}}
      <script id="discord:component-embed" type="application/json">{!! $componentEmbed !!}</script>
    @endif
  @endif

  {{-- Fonts --}}
  @googlefonts
  {{-- FontAwesome styles are critical to avoid "large icon" FOUC, so inline them --}}
  <style>@php include base_path('node_modules/@fortawesome/fontawesome-free/css/svg-with-js.min.css') @endphp</style>

  {{-- Scripts --}}
  @routes
  @vite(['resources/js/app.ts', "resources/js/Pages/{$page['component']}.vue"])
</head>
<body class="no-anim">
<x-inertia::app />
</body>
</html>
