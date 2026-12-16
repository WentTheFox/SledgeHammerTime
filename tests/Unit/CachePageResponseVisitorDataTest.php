<?php

namespace Tests\Unit;

use App\Enums\RouteName;
use App\Http\Middleware\CachePageResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\App;
use Illuminate\Support\Facades\Cache;
use PHPUnit\Framework\Attributes\DataProvider;
use Tests\TestCase;

/**
 * A cached page is served to everyone, so a render that holds anything of one visitor must not be stored
 */
class CachePageResponseVisitorDataTest extends TestCase {
  private const string EMBED = '<script type="application/json" id="discord:component-embed">{"component":{"type":17}}</script>';

  protected function setUp():void {
    parent::setUp();
    config(['app.page_cache.enabled' => true, 'app.url' => 'http://localhost']);
    Cache::flush();
  }

  /**
   * @param array<string, mixed> $page
   */
  private function isStored(array $page):bool {
    $html = '<!DOCTYPE html><html><head>'.self::EMBED.'</head><body><script data-page="app" type="application/json">'
      .json_encode(['component' => 'Picker/IndexComponent', ...$page], JSON_THROW_ON_ERROR)
      .'</script><div data-server-rendered="true" id="app"></div></body></html>';
    $request = Request::create('http://localhost/en');
    $route = app('router')->getRoutes()->match($request);
    $request->setRouteResolver(fn() => $route);
    (new CachePageResponse())->handle($request, fn() => response($html));

    return Cache::get(CachePageResponse::cacheKey(RouteName::HOME, App::getLocale(), null)) !== null;
  }

  public function test_a_page_with_nothing_of_the_visitor_is_stored():void {
    $this->assertTrue($this->isStored(['props' => ['auth' => ['user' => null], 'errors' => (object)[]]]));
  }

  /** @return array<string, array{array<string, mixed>}> */
  public static function visitorPages():array {
    return [
      'a new api key' => [['props' => [], 'flash' => ['newApiKey' => ['token' => '1|secret']]]],
      'a linking error' => [['props' => [], 'flash' => ['accountLinkError' => 'expired']]],
      'a status message' => [['props' => ['status' => 'Saved']]],
      'validation errors' => [['props' => ['errors' => ['name' => 'Required']]]],
      'a logged-in user' => [['props' => ['auth' => ['user' => ['name' => 'Fox']]]]],
    ];
  }

  /** @param array<string, mixed> $page */
  #[DataProvider('visitorPages')]
  public function test_a_page_with_something_of_the_visitor_is_not_stored(array $page):void {
    $this->assertFalse($this->isStored($page));
  }
}
