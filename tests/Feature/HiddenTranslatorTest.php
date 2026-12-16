<?php

namespace Tests\Feature;

use App\Http\Controllers\AuthController;
use App\Models\CrowdinUser;
use App\Models\TranslationCreditOverride;
use App\Models\Translator;
use App\Models\User;
use App\Services\Crowdin\CrowdinCreditsService;
use App\Services\Crowdin\GetTopMembersReportResponse;
use App\Services\Crowdin\ImportCrowdinTranslatorsService;
use Illuminate\Foundation\Testing\DatabaseTransactions;
use ReflectionMethod;
use SocialiteProviders\Manager\OAuth2\User as SocialiteUser;
use Tests\Support\CreatesApiFixtures;
use Tests\TestCase;

/**
 * A hidden translation credit stays hidden when the website account that hid it is gone.
 */
class HiddenTranslatorTest extends TestCase {
  use DatabaseTransactions, CreatesApiFixtures;

  private const int PROJECT = 987654;

  private User $user;
  private CrowdinUser $crowdinUser;

  protected function setUp():void {
    parent::setUp();
    config(['services.crowdin.credits_cache_ttl_minutes' => 0]);
    $this->user = $this->createUser('Shy');
    $this->crowdinUser = CrowdinUser::create(['id' => random_int(1_000_000, 9_999_999), 'username' => 'shy', 'user_id' => $this->user->id]);
    $this->crowdinUser->translators()->create(['project_id' => self::PROJECT, 'language_code' => 'xx', 'translated' => 5]);
  }

  private function hide():TranslationCreditOverride {
    return TranslationCreditOverride::create([
      'crowdin_user_id' => $this->crowdinUser->id,
      'language_code' => 'xx',
      'created_by' => $this->user->id,
      'hide' => true,
    ]);
  }

  private function translator():?Translator {
    return $this->crowdinUser->translators()->where('language_code', 'xx')->first();
  }

  private function creditNames():array {
    return array_column(app(CrowdinCreditsService::class)->refreshLocaleData('xx')['credits'], 'displayName');
  }

  private function import(array $languages):void {
    $report = GetTopMembersReportResponse::fromJson(['data' => [[
      'user' => ['id' => $this->crowdinUser->id, 'username' => 'shy', 'fullName' => 'shy'],
      'translated' => 9,
      'languages' => array_map(fn($id) => ['id' => $id], $languages),
    ]]]);
    $method = new ReflectionMethod(ImportCrowdinTranslatorsService::class, 'persistTranslators');
    $method->invoke(app(ImportCrowdinTranslatorsService::class), $report, self::PROJECT, null);
  }

  public function test_hiding_and_unhiding_is_stored_on_the_translator():void {
    $this->assertSame(['shy'], $this->creditNames());

    $override = $this->hide();
    $this->assertTrue($this->translator()->hide);
    $this->assertSame([], $this->creditNames());

    $override->update(['hide' => false]);
    $this->assertFalse($this->translator()->hide);

    $override->update(['hide' => true]);
    $override->delete();
    $this->assertFalse($this->translator()->hide);
    $this->assertSame(['shy'], $this->creditNames());
  }

  public function test_an_override_that_does_not_hide_leaves_a_hidden_translator_hidden():void {
    $this->translator()->update(['hide' => true]);

    $override = TranslationCreditOverride::create(['crowdin_user_id' => $this->crowdinUser->id, 'language_code' => 'xx', 'created_by' => $this->user->id, 'display_name' => 'Name']);
    $override->update(['display_name' => 'Other']);
    $override->delete();

    $this->assertTrue($this->translator()->hide);
  }

  public function test_hiding_is_stored_even_without_a_translator_row():void {
    $this->translator()->delete();

    $this->hide();

    $this->assertTrue($this->translator()->hide);
  }

  public function test_the_credit_stays_hidden_after_the_account_is_deleted():void {
    $this->hide();

    $this->actingAs($this->user)->delete('/profile')->assertRedirect('/');

    $this->assertSame(0, TranslationCreditOverride::where('crowdin_user_id', $this->crowdinUser->id)->count());
    $this->assertTrue($this->translator()->hide);
    $this->assertSame([], $this->creditNames());
  }

  public function test_the_import_keeps_a_hidden_translator_hidden():void {
    $this->translator()->update(['hide' => true]);

    $this->import(['xx']);
    $this->assertTrue($this->translator()->hide);
    $this->assertSame(9, $this->translator()->translated);

    $this->import(['yy']);
    $this->assertTrue($this->translator()->hide, 'Missing from one report does not forget the choice');
    $this->assertFalse($this->crowdinUser->translators()->where('language_code', 'yy')->first()->hide);
  }

  public function test_the_import_hides_new_rows_of_a_hidden_language():void {
    $this->translator()->update(['hide' => true, 'project_id' => self::PROJECT + 1]);

    $this->import(['xx']);

    $this->assertSame([true, true], $this->crowdinUser->translators()->pluck('hide')->all());
  }

  public function test_linking_the_crowdin_account_again_brings_back_the_hide_setting():void {
    $this->translator()->update(['hide' => true]);
    $newOwner = $this->createUser('Back again');
    $this->crowdinUser->update(['user_id' => null]);

    $data = (new SocialiteUser())
      ->setRaw(['id' => $this->crowdinUser->id])
      ->map(['id' => $this->crowdinUser->id, 'name' => 'shy', 'nickname' => 'shy', 'avatar' => null])
      ->setToken('access-token')
      ->setRefreshToken('refresh-token')
      ->setExpiresIn(3600)
      ->setAccessTokenResponseBody([]);
    (new ReflectionMethod(AuthController::class, 'updateOrCreateCrowdinUser'))->invoke(app(AuthController::class), $data, $newOwner);

    $override = TranslationCreditOverride::where('crowdin_user_id', $this->crowdinUser->id)->sole();
    $this->assertTrue($override->hide);
    $this->assertSame($newOwner->id, $override->created_by);

    $override->update(['hide' => false]);
    $this->assertFalse($this->translator()->hide);
  }

  public function test_the_migration_backfills_existing_hide_overrides():void {
    $this->hide();
    TranslationCreditOverride::create(['crowdin_user_id' => $this->crowdinUser->id, 'language_code' => 'zz', 'created_by' => $this->user->id, 'hide' => true]);
    $migration = require database_path('migrations/2026_12_16_120000_add_hidden_to_translators_table.php');
    $migration->down();
    Translator::where('crowdin_user_id', $this->crowdinUser->id)->where('language_code', 'zz')->delete();

    $migration->up();

    $this->assertSame(['xx' => true, 'zz' => true], $this->crowdinUser->translators()->pluck('hide', 'language_code')->map(fn($hide) => (bool) $hide)->all());
  }
}
