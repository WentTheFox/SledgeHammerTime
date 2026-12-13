<?php

declare(strict_types=1);

use App\Services\DiscordComponentEmbedService;

function buildTestComponentEmbed(array $overrides = []):array {
  return new DiscordComponentEmbedService()->build(...array_merge([
    'siteName' => 'hammertime.cyou',
    'title' => 'HammerTime',
    'description' => 'Generate timestamp indicators for Discord chat messages',
    'url' => 'https://hammertime.cyou/en',
    'imageUrl' => 'https://hammertime.cyou/logos/social.png',
    'buttons' => [
      ['label' => 'Add to Server', 'url' => 'https://hammertime.cyou/add-bot/guild'],
      ['label' => 'Add to My Apps', 'url' => 'https://hammertime.cyou/add-bot/user'],
      ['label' => 'Support Server', 'url' => 'https://hammertime.cyou/discord'],
    ],
  ], $overrides));
}

test('top level is a single container with the theme accent color', function () {
  $payload = buildTestComponentEmbed();

  expect(array_keys($payload))->toBe(['component'])
    ->and($payload['component']['type'])->toBe(17)
    ->and($payload['component']['accent_color'])->toBe(0x5865F2);
});

test('builds header, linked headline, banner, divider and buttons in order', function () {
  $components = buildTestComponentEmbed()['component']['components'];

  expect(array_column($components, 'type'))->toBe([10, 10, 12, 14, 1])
    ->and($components[0]['content'])->toBe('-# hammertime.cyou')
    ->and($components[1]['content'])->toBe("## [HammerTime](https://hammertime.cyou/en)\nGenerate timestamp indicators for Discord chat messages")
    ->and($components[2]['items'][0]['media']['url'])->toBe('https://hammertime.cyou/logos/social.png')
    ->and($components[3])->toBe(['type' => 14, 'divider' => true, 'spacing' => 1]);
});

test('buttons are link buttons with only allowed keys', function () {
  $components = buildTestComponentEmbed()['component']['components'];
  $buttons = end($components)['components'];

  expect($buttons)->toHaveCount(3);
  foreach ($buttons as $button){
    expect($button['type'])->toBe(2)
      ->and($button['style'])->toBe(5)
      ->and(array_diff(array_keys($button), ['id', 'type', 'url', 'style', 'label', 'emoji', 'disabled']))->toBe([]);
  }
});

test('leaves out the banner when there is no image', function () {
  $components = buildTestComponentEmbed(['imageUrl' => null])['component']['components'];

  expect(array_column($components, 'type'))->toBe([10, 10, 14, 1]);
});

test('leaves out the divider and action row when there are no valid buttons', function () {
  $components = buildTestComponentEmbed(['buttons' => [
    ['label' => '', 'url' => 'https://hammertime.cyou'],
    ['label' => 'Relative', 'url' => '/discord'],
  ]])['component']['components'];

  expect(array_column($components, 'type'))->toBe([10, 10, 12]);
});

test('caps the number of buttons at five', function () {
  $buttons = array_map(fn(int $i) => ['label' => "Button $i", 'url' => "https://hammertime.cyou/$i"], range(1, 7));
  $components = buildTestComponentEmbed(['buttons' => $buttons])['component']['components'];

  expect(end($components)['components'])->toHaveCount(5);
});

test('does not link a headline that Discord would not render as a masked link', function () {
  $components = buildTestComponentEmbed(['title' => 'hammertime.cyou'])['component']['components'];

  expect($components[1]['content'])->toStartWith('## hammertime.cyou');
});

test('escapes markdown in the description', function () {
  $components = buildTestComponentEmbed(['description' => 'Time *stamps* for <Discord>'])['component']['components'];

  expect($components[1]['content'])->toEndWith('Time \\*stamps\\* for \\<Discord\\>');
});

test('serialized payload cannot close the script tag and fits the size limit', function () {
  $service = new DiscordComponentEmbedService();
  $json = $service->serialize(buildTestComponentEmbed(['description' => '</script><b>&']));

  expect($json)->not->toBeNull()
    ->and($json)->not->toContain('<')
    ->and($json)->not->toContain('>')
    ->and(strlen($json))->toBeLessThanOrEqual(DiscordComponentEmbedService::MAX_BYTES)
    ->and(json_decode($json, true))->toBeArray();
});

test('serialize returns null when the payload is over the size limit', function () {
  $service = new DiscordComponentEmbedService();

  expect($service->serialize(buildTestComponentEmbed(['description' => str_repeat('a', 4000)])))->toBeNull();
});
