<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

/**
 * A GitHub account that is linked to someone's HammerTime account. Unlinking deletes it, nothing else needs the row.
 *
 * @property int         $id    GitHub's own user ID, which stays the same when the person renames themselves
 * @property string      $login
 * @property string|null $name
 * @property string      $user_id
 */
class GithubUser extends Model {
  public $incrementing = false;

  /**
   * @var list<string>
   */
  protected $fillable = ['id', 'login', 'name', 'user_id'];

  /**
   * @return array{id: int, login: string, name: string|null, url: string, avatarUrl: string}
   */
  public static function uiInfo(int $id, string $login, ?string $name):array {
    return [
      'id' => $id,
      'login' => $login,
      'name' => $name === null || trim($name) === '' ? null : $name,
      'url' => "https://github.com/$login",
      // Addressed by ID, so it follows both a new picture and a new login
      'avatarUrl' => "https://avatars.githubusercontent.com/u/$id?s=64",
    ];
  }

  /**
   * @return array{id: int, login: string, name: string|null, url: string, avatarUrl: string}
   */
  public function mapToUiInfo():array {
    return self::uiInfo($this->id, $this->login, $this->name);
  }

  /**
   * @return BelongsTo<User, $this>
   */
  public function user():BelongsTo {
    return $this->belongsTo(User::class);
  }
}
