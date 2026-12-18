<?php

namespace App\Rules;

use App\Services\AvatarProvider\AvatarResolverService;
use Closure;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Support\Facades\Auth;

class AvatarUri implements ValidationRule {
  protected string $message = 'The :attribute is not a valid avatar URI.';

  public function __construct(protected AvatarResolverService $avatarResolver) {}

  public function validate(string $attribute, mixed $value, Closure $fail):void {
    $validationResult = $this->avatarResolver->validate(Auth::user(), $value);

    if (is_string($validationResult)) {
      $fail($validationResult);
    }
  }
}
