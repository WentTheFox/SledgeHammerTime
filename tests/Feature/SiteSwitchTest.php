<?php

namespace Tests\Feature;

use App\Models\User;
use Illuminate\Foundation\Testing\DatabaseTransactions;
use Illuminate\Support\Str;
use Illuminate\Testing\TestResponse;
use Tests\TestCase;

class SiteSwitchTest extends TestCase {
  use DatabaseTransactions;

  private const string SECRET = 'switch-secret';
  private const string ORIGIN = 'https://hammertime.cyou';

  protected function setUp():void {
    parent::setUp();
    $this->withoutVite();
    config(['services.site_switch.secret' => self::SECRET, 'services.site_switch.origin' => self::ORIGIN]);
  }

  private function ticket(User $user, array $claims = [], string $secret = self::SECRET):string {
    $payload = rtrim(strtr(base64_encode(json_encode([
      'sub' => $user->id,
      'exp' => now()->timestamp + 60,
      'jti' => (string)Str::uuid(),
      'path' => '/en/profile',
      ...$claims,
    ])), '+/', '-_'), '=');

    return "$payload.".hash_hmac('sha256', $payload, $secret);
  }

  private function send(string $ticket, string $origin = self::ORIGIN):TestResponse {
    return $this->withHeader('Origin', $origin)->post('/site-switch', ['ticket' => $ticket]);
  }

  public function test_a_ticket_signs_its_user_in_and_keeps_the_page():void {
    $user = User::factory()->create();

    $this->send($this->ticket($user))->assertRedirect('/en/profile');

    $this->assertAuthenticatedAs($user);
  }

  public function test_a_ticket_works_once():void {
    $ticket = $this->ticket(User::factory()->create());
    $this->send($ticket)->assertRedirect();

    $this->send($ticket)->assertForbidden();
  }

  public function test_bad_tickets_sign_nobody_in():void {
    $user = User::factory()->create();

    $this->send($this->ticket($user, secret: 'other'))->assertForbidden();
    $this->send($this->ticket($user, ['exp' => now()->timestamp - 1]))->assertForbidden();
    $this->send($this->ticket($user, ['exp' => now()->timestamp + 3600]))->assertForbidden();
    $this->send($this->ticket($user), 'https://evil.example')->assertForbidden();
    $this->send('garbage')->assertForbidden();
    $this->assertGuest();
  }

  public function test_it_never_redirects_off_the_site():void {
    foreach (['//evil.example', '/\\evil.example', 'https://evil.example', "/\t/evil.example"] as $path){
      $this->send($this->ticket(User::factory()->create(), ['path' => $path]))->assertRedirect('/');
    }
  }

  public function test_it_is_gone_without_a_secret():void {
    config(['services.site_switch.secret' => null]);

    $this->send($this->ticket(User::factory()->create()))->assertNotFound();
  }
}
