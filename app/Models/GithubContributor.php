<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Model;

/**
 * Someone with commits in the repository, as of the last sync with GitHub
 *
 * @property int    $id
 * @property string $login
 * @property int    $contributions
 */
class GithubContributor extends Model {
  public $incrementing = false;

  /**
   * @var list<string>
   */
  protected $fillable = ['id', 'login', 'contributions'];
}
