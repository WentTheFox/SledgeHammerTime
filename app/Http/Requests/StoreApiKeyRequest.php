<?php

namespace App\Http\Requests;

use App\Enums\ApiKeyScope;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Validation\Rule;

class StoreApiKeyRequest extends FormRequest {
  /**
   * The lifetimes the page offers, in days. No value means the key does not expire.
   */
  public const array EXPIRY_DAYS = [30, 90, 365];

  public function authorize():bool {
    return $this->user() !== null;
  }

  /**
   * @return array<string, ValidationRule|array<mixed>|string>
   */
  public function rules():array {
    return [
      'name' => ['required', 'string', 'min:1', 'max:64'],
      // Only an account linked to the user can be used, so one can not act as somebody else
      'discord_user_id' => ['required', Rule::exists('discord_users', 'id')->where('user_id', $this->user()?->id)],
      'scopes' => ['required', 'array', 'min:1'],
      'scopes.*' => ['required', Rule::enum(ApiKeyScope::class)],
      'expires_in_days' => ['nullable', 'integer', Rule::in(self::EXPIRY_DAYS)],
    ];
  }
}
