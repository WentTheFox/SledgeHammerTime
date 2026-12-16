<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;
use Illuminate\Support\Str;

/**
 * Hiding a translation credit used to exist only as a credit override, which is deleted with the account that made it.
 */
return new class extends Migration {
  public function up():void {
    Schema::table('translators', function (Blueprint $table) {
      $table->boolean('hide')->default(false);
    });

    foreach (DB::table('translation_credit_overrides')->where('hide', true)->get() as $override){
      $key = ['crowdin_user_id' => $override->crowdin_user_id, 'language_code' => $override->language_code];
      if (DB::table('translators')->where($key)->update(['hide' => true]) === 0){
        // The import used to skip hidden translators and clean up their rows
        DB::table('translators')->insert($key + [
          'id' => (string) Str::uuid(),
          'project_id' => (int) config('services.crowdin.project_id'),
          'hide' => true,
          'created_at' => now(),
          'updated_at' => now(),
        ]);
      }
    }
  }

  public function down():void {
    Schema::table('translators', function (Blueprint $table) {
      $table->dropColumn('hide');
    });
  }
};
