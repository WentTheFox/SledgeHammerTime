<?php

namespace Tests\Feature;

use Tests\TestCase;

class DiscordComponentEmbedTest extends TestCase {
  public function test_the_home_page_carries_a_discord_component_embed_with_picker_api_and_bot_buttons():void {
    $response = $this->get('/en')->assertOk();

    $this->assertStringContainsString('/logos/social.png?v=2', $response->getContent(), 'The Open Graph image is versioned, so a regenerated image is not served from Discord\'s cache');

    $this->assertMatchesRegularExpression('#<script id="discord:component-embed" type="application/json">(.*?)</script>#s', $response->getContent());
    preg_match('#<script id="discord:component-embed" type="application/json">(.*?)</script>#s', $response->getContent(), $matches);
    $payload = json_decode($matches[1], true, flags: JSON_THROW_ON_ERROR);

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
      $this->assertMatchesRegularExpression('#<script id="discord:component-embed" type="application/json">(.*?)</script>#s', $response->getContent());
      preg_match('#<script id="discord:component-embed" type="application/json">(.*?)</script>#s', $response->getContent(), $matches);
      $payload = json_decode($matches[1], true, flags: JSON_THROW_ON_ERROR);
      $media = collect($payload['component']['components'])->firstWhere('type', 12);
      $this->assertSame(config('app.url').'/logos/'.$file.'?v=2', $media['items'][0]['media']['url'], $uri.' should use '.$file.' as its embed banner too');
    }
  }
}
