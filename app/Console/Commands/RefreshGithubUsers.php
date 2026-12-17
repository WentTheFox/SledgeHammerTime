<?php

namespace App\Console\Commands;

use App\Services\Github\GithubContributorsService;
use Illuminate\Console\Command;

class RefreshGithubUsers extends Command {
  /**
   * @var string
   */
  protected $signature = 'github:refresh-users';

  /**
   * @var string
   */
  protected $description = 'Refresh the contributor credits, and the login and name of every linked GitHub account';

  public function handle(GithubContributorsService $service):int {
    $refreshed = $service->refreshLinkedAccounts();
    $this->info("Refreshed $refreshed GitHub accounts");
    $contributors = $service->refreshContributors();
    $this->info("Found $contributors contributors");

    return self::SUCCESS;
  }
}
