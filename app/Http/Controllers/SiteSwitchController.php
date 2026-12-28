<?php

namespace App\Http\Controllers;

use App\Models\User;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Cache;

/**
 * Signs in someone who switches over from the site that replaced this one. That site signs a short-lived ticket naming them,
 * with a secret only the two share, and their browser posts it here.
 */
class SiteSwitchController extends Controller {
  private const int MAX_LIFETIME_SECONDS = 120;

  public function __invoke(Request $request):RedirectResponse {
    $secret = (string)config('services.site_switch.secret');
    abort_if($secret === '', 404);
    // Keeps another page from signing its visitor in as whoever that page holds a ticket for
    abort_unless($request->headers->get('Origin') === config('services.site_switch.origin'), 403);

    [$payload, $signature] = array_pad(explode('.', $request->string('ticket')->value(), 2), 2, '');
    abort_unless(hash_equals(hash_hmac('sha256', $payload, $secret), $signature), 403);

    $claims = json_decode(base64_decode(strtr($payload, '-_', '+/')), true);
    abort_unless(is_array($claims), 403);
    $expires = (int)($claims['exp'] ?? 0);
    $id = (string)($claims['jti'] ?? '');
    abort_unless($expires >= now()->timestamp && $expires <= now()->timestamp + self::MAX_LIFETIME_SECONDS && $id !== '', 403);
    // A ticket signs in once. The key outlives the ticket.
    abort_unless(Cache::add("site-switch-used-$id", true, self::MAX_LIFETIME_SECONDS * 2), 403);

    $user = User::find((string)($claims['sub'] ?? ''));
    abort_unless($user !== null, 403);

    Auth::login($user);
    $request->session()->regenerate();

    $path = (string)($claims['path'] ?? '');

    // A path on this site only: `//host` and `/\host` would leave it
    return redirect(preg_match('#^/(?![/\\\\])[^\\x00-\\x20\\\\]*$#', $path) === 1 ? $path : '/');
  }
}
