<?php

return [

  /*
  |--------------------------------------------------------------------------
  | Third Party Services
  |--------------------------------------------------------------------------
  |
  | This file is for storing the credentials for third party services such
  | as Mailgun, Postmark, AWS and more. This file provides the de facto
  | location for this type of information, allowing packages to have
  | a conventional file to locate the various service credentials.
  |
  */

  'mailgun' => [
    'domain' => env('MAILGUN_DOMAIN'),
    'secret' => env('MAILGUN_SECRET'),
    'endpoint' => env('MAILGUN_ENDPOINT', 'api.mailgun.net'),
    'scheme' => 'https',
  ],

  'postmark' => [
    'token' => env('POSTMARK_TOKEN'),
  ],

  'ses' => [
    'key' => env('AWS_ACCESS_KEY_ID'),
    'secret' => env('AWS_SECRET_ACCESS_KEY'),
    'region' => env('AWS_DEFAULT_REGION', 'us-east-1'),
  ],

  'discord' => [
    'client_id' => env('DISCORD_CLIENT_ID'),
    'client_secret' => env('DISCORD_CLIENT_SECRET'),
    'bot_token' => env('DISCORD_BOT_TOKEN'),
    'base_url' => 'https://discord.com/api/v10/',
    // Changed in controllers, but required in config
    'redirect' => 'https://example.com',
    'invite_url' => env('DISCORD_INVITE_URL'),
    'credits_webhook_url' => env('DISCORD_CREDITS_WEBHOOK_URL'),
    'credits_reviewer_role_id' => env('DISCORD_CREDITS_REVIEWER_ROLE_ID'),
  ],

  'crowdin' => [
    'client_id' => env('CROWDIN_CLIENT_ID'),
    'client_secret' => env('CROWDIN_CLIENT_SECRET'),
    'base_url' => 'https://api.crowdin.com/api/v2',
    'api_key' => env('CROWDIN_API_KEY'),
    'project_id' => env('CROWDIN_PROJECT_ID'),
    'project_identifier' => env('CROWDIN_PROJECT_IDENTIFIER'),
    'project_identifiers_for_credits' => env('CROWDIN_PROJECT_IDENTIFIERS_FOR_CREDITS'),
    'developer_id' => env('CROWDIN_DEVELOPER_ID'),
    'report_cache' => env('CROWDIN_REPORT_CACHE'),
    'report_cache_expiration' => env('CROWDIN_REPORT_CACHE_EXPIRATION', 3600),
    'report_debug' => env('CROWDIN_REPORT_DEBUG'),
    'credits_cache_ttl_minutes' => env('CROWDIN_CREDITS_CACHE_TTL_MINUTES', 60),
    // Changed in controllers, but required in config
    'redirect' => 'https://example.com',
  ],

  // An OAuth App, for linking GitHub accounts from the profile. Linking is not offered while these are unset.
  'github' => [
    'client_id' => env('GITHUB_CLIENT_ID'),
    'client_secret' => env('GITHUB_CLIENT_SECRET'),
    // Changed in controllers, but required in config
    'redirect' => 'https://example.com',
    // People who asked not to be in the contributor credits: GitHub logins or user IDs, separated by spaces or commas
    'contributors_exclude' => env('GITHUB_CONTRIBUTORS_EXCLUDE', ''),
  ],

  'top-gg' => [
    'token' => env('TOP_GG_TOKEN'),
    'base_url' => 'https://top.gg/api',
  ],

  'discord-bot-list' => [
    'token' => env('DISCORD_BOT_LIST_TOKEN'),
    'base_url' => 'https://discordbotlist.com/api/v1',
    'bot_id' => env('DISCORD_BOT_LIST_BOT_ID'),
  ],

  'sentry' => [
    'host' => env('SENTRY_HOST'),
    'project_ids' => array_filter(explode(',', env('SENTRY_PROJECT_IDS', ''))),
  ],

  // Shared with the frontend via the developerUrl/developerContactUrl/developerAvatarUrl
  // Inertia props (HandleInertiaRequests::getGlobalSharedArray) - single source of truth
  // for both.
  'developer' => [
    'url' => env('DEVELOPER_URL', 'https://went.tf'),
    'contact_url' => env('DEVELOPER_CONTACT_URL', 'https://went.tf/#contact'),
    'avatar_url' => env('DEVELOPER_AVATAR_URL', 'https://gravatar.com/avatar/f341ebe7cfc73b35ff4ec66897b5c30d?size=64'),
  ],

  // Where the public API and the MCP server can be reached, shown on the API page
  'public_api' => [
    'url' => env('PUBLIC_API_URL', 'https://api.hammertime.cyou'),
  ],

  // The site that replaced this one, which signs its users in here when they switch over (SiteSwitchController)
  'site_switch' => [
    'secret' => env('SITE_SWITCH_SECRET'),
    'origin' => env('SITE_SWITCH_ORIGIN', 'https://hammertime.cyou'),
  ],

  // Shared secret of the /internal endpoints, which only the API server (packages/api in HammerTimeBot) may call
  'internal_api' => [
    'secret' => env('INTERNAL_API_SECRET'),
  ],
];
