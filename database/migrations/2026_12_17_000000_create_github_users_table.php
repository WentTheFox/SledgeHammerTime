<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

/**
 * GitHub accounts people linked from their profile, which is where the contributor credits get their current name from
 */
return new class extends Migration {
  public function up():void {
    Schema::create('github_users', function (Blueprint $table) {
      $table->unsignedBigInteger('id')->primary();
      $table->string('login');
      $table->string('name')->nullable();
      $table->foreignUuid('user_id')->constrained()->cascadeOnDelete();
      $table->timestampsTz();
    });
  }

  public function down():void {
    Schema::dropIfExists('github_users');
  }
};
