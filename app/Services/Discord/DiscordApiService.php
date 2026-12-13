<?php

declare(strict_types=1);

namespace App\Services\Discord;

use Illuminate\Container\Attributes\Singleton;
use Illuminate\Http\Client\PendingRequest;
use Illuminate\Support\Facades\Http;

#[Singleton]
class DiscordApiService {
  protected function createPendingRequest():PendingRequest {
    return Http::asJson()
      ->baseUrl(config('services.discord.base_url'))
      ->withHeaders([
        'Authorization' => sprintf('Bot %s', config('services.discord.bot_token')),
        'Accept' => 'application/json',
      ]);
  }

  /**
   * Revokes one of the app's OAuth tokens for a Discord account with Discord, so the grant goes away on
   * Discord's side too and not only in our database. Callers treat this as best effort: a network failure
   * here must not block unlinking or deleting the local account, whose token is cleared either way.
   */
  public function revokeOAuthToken(string $token, string $tokenTypeHint):void {
    Http::asForm()
      ->timeout(5)
      ->post('https://discord.com/api/oauth2/token/revoke', [
        'client_id' => config('services.discord.client_id'),
        'client_secret' => config('services.discord.client_secret'),
        'token' => $token,
        'token_type_hint' => $tokenTypeHint,
      ]);
  }

  public function getUser(string $id):GetUserResponse {
    $response = $this->createPendingRequest()->get(sprintf('/users/%s', $id));

    return GetUserResponse::fromResponse($response);
  }

  /**
   * The app's approximate server count, as reported by Discord itself. Used instead of a
   * bot-pushed shard stats table so it stays correct regardless of how the bot is deployed
   * (webhook mode has no gateway/shard connection to count guilds from locally).
   */
  public function getApproximateGuildCount():int {
    $response = $this->createPendingRequest()->get('/applications/@me')->throw();

    return (int)$response->json('approximate_guild_count');
  }
}
