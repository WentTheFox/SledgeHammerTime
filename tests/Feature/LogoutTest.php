<?php

namespace Tests\Feature;

use Illuminate\Foundation\Testing\DatabaseTransactions;
use Tests\Support\CreatesApiFixtures;
use Tests\TestCase;

class LogoutTest extends TestCase {
  use DatabaseTransactions, CreatesApiFixtures;

  public function test_logging_out_redirects_to_the_home_page():void {
    $this->actingAs($this->createUser('Leaving'))->post('/logout')->assertRedirect('/');

    $this->assertGuest();
  }

  public function test_logging_out_from_an_inertia_page_loads_the_home_page_anew():void {
    $this->actingAs($this->createUser('Leaving'))
      ->post('/logout', [], ['X-Inertia' => 'true'])
      ->assertStatus(409)
      ->assertHeader('X-Inertia-Location', '/');

    $this->assertGuest();
  }
}
