<?php

namespace App\Http\Middleware;

use App\Services\ContentSecurityPolicy;
use Closure;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Config;
use Symfony\Component\HttpFoundation\Response;

/**
 * Sends the Content-Security-Policy (see ContentSecurityPolicy) with the report endpoint from `app.csp.report_uri`;
 * nothing is sent while that is empty. It is report-only unless `app.csp.enforce` is on. Set as a header on the final response, so it also covers
 * cached pages and never becomes part of the stored HTML.
 */
class AddContentSecurityPolicy {
  /**
   * @param Closure(Request): (Response) $next
   */
  public function handle(Request $request, Closure $next): Response {
    $response = $next($request);

    $reportUri = (string)Config::get('app.csp.report_uri', '');
    if ($reportUri === '' || !$this->isHtmlDocument($response)) {
      return $response;
    }

    $hashes = ContentSecurityPolicy::inlineScriptHashes((string)$response->getContent());
    $header = Config::get('app.csp.enforce') ? 'Content-Security-Policy' : 'Content-Security-Policy-Report-Only';
    $response->headers->set($header, ContentSecurityPolicy::build($hashes, $reportUri, (string)Config::get('app.csp.img_src_extra', '')));
    $response->headers->set('Reporting-Endpoints', ContentSecurityPolicy::reportingEndpoints($reportUri));

    return $response;
  }

  /** Only full pages carry scripts: not Inertia's JSON navigations, redirects, 304s or the API. */
  private function isHtmlDocument(Response $response): bool {
    if ($response->getStatusCode() === 304 || $response->isRedirection() || $response->headers->has('X-Inertia')) {
      return false;
    }

    return str_contains(strtolower((string)$response->headers->get('Content-Type')), 'text/html');
  }
}
