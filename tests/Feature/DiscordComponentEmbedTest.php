<?php

namespace Tests\Feature;

use Illuminate\Testing\TestResponse;
use Tests\TestCase;

class DiscordComponentEmbedTest extends TestCase {
  /**
   * Extracts and decodes the embed payload from the page. The payload text as rendered must not contain
   * a raw "<": Blade's @json HEX-escapes it (and >, &, quotes), so no payload value can close the
   * script tag or inject markup, whatever the translations or configuration contain.
   */
  private function embedPayload(TestResponse $response):array {
    $this->assertMatchesRegularExpression('#<script id="discord:component-embed" type="application/json">(.*?)</script>#s', $response->getContent());
    preg_match('#<script id="discord:component-embed" type="application/json">(.*?)</script>#s', $response->getContent(), $matches);
    $this->assertStringNotContainsString('<', $matches[1], 'The payload text must not contain a raw < that could close the script tag');

    return json_decode($matches[1], true, flags: JSON_THROW_ON_ERROR);
  }

  public function test_the_home_page_carries_a_discord_component_embed_with_picker_api_and_bot_buttons():void {
    $response = $this->get('/en')->assertOk();

    $this->assertStringContainsString('/logos/social.png?v=2', $response->getContent(), 'The Open Graph image is versioned, so a regenerated image is not served from Discord\'s cache');

    $payload = $this->embedPayload($response);

    $components = $payload['component']['components'];
    $media = collect($components)->firstWhere('type', 12);
    $this->assertSame(config('app.url').'/logos/social.png?v=2', $media['items'][0]['media']['url']);

    $buttons = collect($components)->firstWhere('type', 1)['components'];
    $this->assertSame([
      ['label' => 'Timestamp Picker', 'url' => url('/')],
      ['label' => 'API', 'url' => url('/api')],
      ['label' => 'Discord App', 'url' => url('/add-bot')],
    ], array_map(fn($button) => ['label' => $button['label'], 'url' => $button['url']], $buttons));
  }

  public function test_other_named_pages_use_their_own_social_image():void {
    foreach (['/en/api' => 'social-api.png', '/en/app' => 'social-app.png', '/en/legal' => 'social-legal.png', '/en/add-bot' => 'social-add-bot.png'] as $uri => $file){
      $response = $this->get($uri)->assertOk();

      $this->assertStringContainsString('/logos/'.$file.'?v=2', $response->getContent(), $uri.' should reference '.$file.' in its Open Graph image');
      $payload = $this->embedPayload($response);
      $media = collect($payload['component']['components'])->firstWhere('type', 12);
      $this->assertSame(config('app.url').'/logos/'.$file.'?v=2', $media['items'][0]['media']['url'], $uri.' should use '.$file.' as its embed banner too');
    }
  }

  public function test_a_malicious_app_name_cannot_break_out_of_the_embed_script_tag():void {
    config(['app.name' => '</script><script>alert(1)</script>']);

    $response = $this->get('/en')->assertOk();

    $this->assertStringNotContainsString('</script><script>alert(1)', $response->getContent(), 'No raw script-closing sequence from the app name may reach the page');
    $payload = $this->embedPayload($response);
    $headline = $payload['component']['components'][1]['content'];
    $this->assertStringContainsString('alert', $headline, 'The name is present only as inert payload text');
  }
}
