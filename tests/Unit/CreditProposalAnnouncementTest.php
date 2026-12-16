<?php

namespace Tests\Unit;

use App\Http\Controllers\CreditOverrideController;
use App\Models\CrowdinUser;
use App\Models\TranslationCreditOverrideProposal;
use Illuminate\Http\Client\Request;
use Illuminate\Support\Facades\Http;
use ReflectionMethod;
use Tests\TestCase;

class CreditProposalAnnouncementTest extends TestCase {
  /**
   * @return array<string, mixed>
   */
  private function announce(?string $roleId):array {
    config([
      'services.discord.credits_webhook_url' => 'https://discord.com/api/webhooks/1/token',
      'services.discord.credits_reviewer_role_id' => $roleId,
    ]);
    Http::fake(['*' => Http::response()]);

    $crowdinUser = (new CrowdinUser())->forceFill(['id' => 7, 'username' => 'ada', 'full_name' => "Ada\n@here **L**"]);
    $proposal = (new TranslationCreditOverrideProposal())->forceFill([
      'id' => '0191f2a0-0000-7000-8000-000000000000',
      'display_name' => "@everyone [click](https://evil.example)\nURL: https://fine.example",
    ]);
    $method = new ReflectionMethod(CreditOverrideController::class, 'sendDiscordWebhook');
    $method->invoke(app(CreditOverrideController::class), $proposal, $crowdinUser, 'de');

    $sent = null;
    Http::assertSent(function (Request $request) use (&$sent) {
      $sent = $request->data();

      return true;
    });

    return $sent;
  }

  public function test_only_the_reviewer_role_can_be_mentioned():void {
    $this->assertSame(['parse' => [], 'roles' => ['4242']], $this->announce('4242')['allowed_mentions'] ?? null);
  }

  public function test_nobody_can_be_mentioned_without_a_reviewer_role():void {
    $this->assertSame(['parse' => [], 'roles' => []], $this->announce(null)['allowed_mentions'] ?? null);
  }

  public function test_names_are_escaped_and_stay_on_their_line():void {
    $content = $this->announce('4242')['components'][0]['components'][0]['content'];

    $this->assertStringContainsString('Display name: @everyone \[click\]\(https://evil.example\) URL: https://fine.example', $content);
    $this->assertStringContainsString('User: [Ada @here \*\*L\*\* (ada)](<', $content);
    $this->assertStringNotContainsString("\nURL: https://fine.example", $content);
  }
}
