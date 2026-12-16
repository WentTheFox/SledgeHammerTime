<!DOCTYPE html>
<html lang="{{ str_replace('_', '-', $locale) }}">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="robots" content="noindex">
  <title>{{ __('global.botLogin.heading', [], $locale) }}</title>
  <style>
    :root { color-scheme: light dark; }
    body { margin: 0; min-height: 100vh; display: flex; align-items: center; justify-content: center; padding: 16px; font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif; }
    main { max-width: 32rem; padding: 1.5rem; border: 1px solid rgba(128,128,128,.3); border-radius: .5rem; }
    .name { font-size: 1.25rem; font-weight: 600; overflow-wrap: anywhere; }
    button { padding: .5rem 1rem; border: 0; border-radius: .3rem; background: #5865f2; color: #fff; font: inherit; cursor: pointer; }
  </style>
</head>
<body>
  <main>
    <h1>{{ __('global.botLogin.heading', [], $locale) }}</h1>
    <p>{{ __('global.botLogin.account', [], $locale) }}</p>
    <p class="name"><bdi>{{ $name }}</bdi></p>
    <p>{{ __('global.botLogin.warning', [], $locale) }}</p>
    <form method="post">
      @csrf
      <button type="submit">{{ __('global.botLogin.continue', [], $locale) }}</button>
    </form>
  </main>
</body>
</html>
