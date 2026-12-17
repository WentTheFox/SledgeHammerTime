<?php

namespace App\Enums;

enum SocialProvider: string {
  case Discord = 'discord';
  case Crowdin = 'crowdin';
  case Github = 'github';
}
