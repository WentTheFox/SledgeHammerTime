# Known differences

Findings from the parity suite that were not simply fixed in the Rust app. Delete an entry once it is resolved.

## Needs a decision

- **The p95 line of the webhook delivery chart is computed differently.** The PHP app takes `percentile_cont(0.95)` of
  `avg_duration_ms` (`BotInfoController::collectWebhookDeliveryStats`), so for a bucket with one row the "95th percentile" equals the
  average. The Rust app takes the percentile of the stored `p95_duration_ms` column (`webhook_delivery_stats.rs`), which draws visibly
  higher spikes. Rust's looks like the intended one. The fixture keeps p95 equal to the average so the suite does not depend on it.

- **Paths without a language** (`/app`, `/legal`, `/settings`, …) redirect to the visitor's language in PHP (`/hu/app`). The Rust app
  serves them in place, which gives every page a second URL.
- **Where signed-out visitors are sent.** `/en/settings` and `/en/profile` redirect to `/en/login` in PHP. In Rust they go straight to
  the OAuth redirect, and not even to the same one: `/oauth/redirect/discord` from settings, `/auth/discord/redirect` from profile.
- **Invalid bot login links** (missing or forged signature) redirect in PHP and answer a bare 400 in Rust. An expired link from the bot
  is the common way to see this.
- **Status codes of invalid requests to `/frontend/*`**: `app-usage` without a query is 422 in PHP and 400 in Rust;
  `translation-progress/<not a language>` is 200 in PHP and 404 in Rust.

- **The sitemap lists the Chinese locales differently** (`/zh` in PHP).

- **A format the bot has registered no name for** is a blank row in the PHP app's format dropdown and the raw letter (`d`, `t`, …) in
  the Rust app's. The bot registers all of them, and so does the fixture.

## Intended

- `/frontend/user-info` answers `null` to a signed-out visitor instead of 401, because the cached pages ask it on every load.

## Look wrong in both apps

These render identically, so the suite passes. Fixing one means fixing it in both apps.

- **The focus ring of the hour field in the time popup is larger than the field.** It spills past the left and bottom edges of the
  input group and cuts into the `:` separator. Home page, separate inputs, press the time input.
- **The clock hand is drawn through the inner `6`** on its way to the outer ring. Home page, any time or date-time popup at 6 o'clock.

## Only in the PHP app

- **The display name field on the profile page is only sometimes focused on load.** It has an `autofocus` attribute on an input that
  is disabled until hydration. The Rust app focuses it after mounting. The suite blurs it before comparing.

- **A translator cannot delete their account.** `DELETE /profile` answers 500: deleting the user cascades to their `crowdin_users`
  row, and `translators.crowdin_user_id` references that row without `ON DELETE`, so the transaction is rolled back. Affects anyone
  with a linked Crowdin account that has contributed translations. The Rust schema has no such key.

- **`/settings` answers 500 until the bot has registered both the `format` and the `columns` option**
  (`Undefined array key "columns"`, `BotSettingsController::getBotTranslations`). The Rust app renders. The fixture registers both.
- **The advanced settings form reads the wrong defaults**: `defaultAt12Hour` starts from the stored `defaultAtHour`, and `columns`
  starts from the first *format* option (`UserSettingsForm.vue`). The Rust port does not do this.

- **`/frontend/local-settings` answers 500 to a GET without a session.** The Rust app answers 200.

## Waiting for a deploy of `main`

The suite compares against the published production image, so these fail until the matching changes on `main` are live.

- Corrected translations from the Rust branch, ported to the PHP language files: fails the `hu`, `ar` and `ja` page tests.
- Connected accounts and translation credit languages are listed in a stable order. The fixture inserts them in that order, so
  this does not fail anything in the meantime.
