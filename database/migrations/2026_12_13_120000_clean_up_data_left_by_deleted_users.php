<?php

use App\Models\DiscordUser;
use App\Models\User;
use App\Services\Discord\DiscordUserService;
use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\DB;

/**
 * Deleting an account used to remove only the users row (see ProfileController::destroy()), leaving behind API key
 * rows and Discord accounts that still pointed at the missing user and kept their OAuth tokens and bot settings.
 * This removes what those earlier deletions left, the same way deleting an account does now. Only rows whose user
 * no longer exists are touched, so it can be run again. (Tokens of already-deleted accounts cannot be revoked with
 * Discord from here, they are only cleared locally, as they would be on unlink.)
 */
return new class extends Migration {
  public function up():void {
    DB::table('personal_access_tokens')
      ->where('tokenable_type', User::class)
      ->whereNotExists(fn($query) => $query->select(DB::raw(1))->from('users')->whereColumn('users.id', 'personal_access_tokens.tokenable_id'))
      ->delete();

    $orphanedDiscordUsers = DiscordUser::whereNotNull('user_id')
      ->whereNotExists(fn($query) => $query->select(DB::raw(1))->from('users')->whereColumn('users.id', 'discord_users.user_id'))
      ->get();
    foreach ($orphanedDiscordUsers as $discordUser){
      app(DiscordUserService::class)->clearSettingsCache($discordUser);
    }
    DB::table('settings')
      ->whereIn('discord_user_id', $orphanedDiscordUsers->modelKeys())
      ->delete();

    DB::table('discord_users')
      ->whereNotNull('user_id')
      ->whereNotExists(fn($query) => $query->select(DB::raw(1))->from('users')->whereColumn('users.id', 'discord_users.user_id'))
      ->update([
        'user_id' => null,
        'access_token' => null,
        'refresh_token' => null,
        'scopes' => null,
        'token_expires' => null,
      ]);
  }

  /**
   * Deleted data can not be brought back
   */
  public function down():void {
  }
};
