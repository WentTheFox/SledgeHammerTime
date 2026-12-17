<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

/**
 * Who has commits in the repository, as of the last sync with GitHub
 */
return new class extends Migration {
  public function up():void {
    Schema::create('github_contributors', function (Blueprint $table) {
      $table->unsignedBigInteger('id')->primary();
      $table->string('login');
      $table->unsignedBigInteger('contributions');
      $table->timestampsTz();
    });
  }

  public function down():void {
    Schema::dropIfExists('github_contributors');
  }
};
