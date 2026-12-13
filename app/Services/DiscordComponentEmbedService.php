<?php

namespace App\Services;

/**
 * Builds the Discord Component Embed of a page: when a link to the site is posted in Discord,
 * its crawler reads this payload from the page <head> and shows it as a Components V2 container
 * instead of the plain Open Graph preview (which stays in place as the fallback).
 *
 * @see https://docs.discord.com/developers/link-previews/component-embeds
 *
 * Rules enforced by Discord (the whole payload is dropped if any is broken):
 * - the top level is exactly one Container (type 17)
 * - at most 40 components and 3000 bytes serialized (escape sequences count at full length)
 * - buttons must be link buttons (style 5) with only id/type/url/style/label/emoji/disabled keys
 * - media URLs must be absolute http(s) URLs
 */
class DiscordComponentEmbedService {
  /** Same as the theme-color meta tag (#5865F2) */
  public const int ACCENT_COLOR = 0x5865F2;

  public const int MAX_BYTES = 3000;

  public const int MAX_BUTTONS = 5;

  /**
   * The payload to hand to Blade's @json directive, which escapes it for the inline script tag.
   *
   * @param string $siteName Shown as the small header line
   * @param string $title Headline, linked to $url when Discord can show it as a masked link
   * @param string $description Text under the headline
   * @param string $url Absolute URL of the page
   * @param string|null $imageUrl Absolute URL of the banner, left out when null
   * @param array<array{label: string, url: string}> $buttons Link buttons below the banner
   *
   * @return array{component: array{type: int, accent_color: int, components: list<array<string, mixed>>}}|null
   *         Null when the payload as @json will encode it is over Discord's size limit, in which case the
   *         Open Graph tags are used on their own
   */
  public function build(
    string $siteName,
    string $title,
    string $description,
    string $url,
    ?string $imageUrl = null,
    array $buttons = [],
  ):?array {
    $linked = self::isLinkableText($title) && self::isHttpUrl($url);
    $headline = $linked ? "[$title]($url)" : self::escapeMarkdown($title);

    $components = [
      ['type' => 10, 'content' => '-# '.self::escapeMarkdown($siteName)],
      ['type' => 10, 'content' => "## $headline\n".self::escapeMarkdown($description)],
    ];

    if ($imageUrl !== null && self::isHttpUrl($imageUrl)){
      $components[] = [
        'type' => 12,
        'items' => [
          ['media' => ['url' => $imageUrl], 'description' => $title],
        ],
      ];
    }

    $linkButtons = [];
    foreach ($buttons as $button){
      $label = trim($button['label']);
      $buttonUrl = $button['url'];
      if ($label === '' || !self::isHttpUrl($buttonUrl)){
        continue;
      }
      // Button labels are capped at 80 characters by Discord
      $linkButtons[] = ['type' => 2, 'style' => 5, 'label' => mb_substr($label, 0, 80), 'url' => $buttonUrl];
      if (count($linkButtons) >= self::MAX_BUTTONS){
        break;
      }
    }

    if (!empty($linkButtons)){
      $components[] = ['type' => 14, 'divider' => true, 'spacing' => 1];
      $components[] = ['type' => 1, 'components' => $linkButtons];
    }

    $payload = [
      'component' => [
        'type' => 17,
        'accent_color' => self::ACCENT_COLOR,
        'components' => $components,
      ],
    ];

    // Measured with the flags Blade's @json directive encodes with, as that is the form Discord receives
    $encoded = json_encode($payload, JSON_HEX_TAG | JSON_HEX_APOS | JSON_HEX_AMP | JSON_HEX_QUOT | JSON_THROW_ON_ERROR);

    return strlen($encoded) <= self::MAX_BYTES ? $payload : null;
  }

  /**
   * Discord doesn't render a masked link whose text has characters it thinks could hide where it
   * goes, or that looks like a URL. Which ones isn't documented, so only text made of letters,
   * numbers and plain punctuation is linked. The Hangul fillers are letters that show as nothing.
   */
  public static function isLinkableText(string $text):bool {
    return preg_match("/^[\p{L}\p{M}\p{N} .,:'!?&+\-]+$/u", $text) === 1
      && preg_match('/[\x{115f}\x{1160}\x{3164}\x{ffa0}]/u', $text) !== 1
      && preg_match('/\.\S/u', $text) !== 1;
  }

  public static function escapeMarkdown(string $text):string {
    return preg_replace('/[\\\\*_~`|<>\[\]()#]/u', '\\\\$0', $text);
  }

  private static function isHttpUrl(string $url):bool {
    return strlen($url) <= 2048 && preg_match('~^https?://~i', $url) === 1;
  }
}
