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

- **Login links requested over another hostname** point at `APP_URL` in the Rust app. The PHP app builds them from the request's `Host`,
  which in the cluster is a service name.
- **The privacy policy link in telemetry answers** uses the site's own locale path (`/en/legal`). PHP puts the Discord locale in it
  (`/en-US/legal`), which both apps redirect to the former.
- **The privacy policy on contributor credits.** Code contributors can change or hide their credit themselves in the Rust app, and
  its policy says so, in English and Hungarian. Ends with the cutover.
- `/frontend/user-info` answers `null` to a signed-out visitor instead of 401, because the cached pages ask it on every load.

## Look wrong in both apps

These render identically, so the suite passes. Fixing one means fixing it in both apps.

- **The focus ring of the hour field in the time popup is larger than the field.** It spills past the left and bottom edges of the
  input group and cuts into the `:` separator. Home page, separate inputs, press the time input.
- **The clock hand is drawn through the inner `6`** on its way to the outer ring. Home page, any time or date-time popup at 6 o'clock.

## Only in the PHP app

- **The display name field on the profile page is only sometimes focused on load.** It has an `autofocus` attribute on an input that
  is disabled until hydration. The Rust app focuses it after mounting. The suite blurs it before comparing.

- **`/settings` answers 500 until the bot has registered both the `format` and the `columns` option**
  (`Undefined array key "columns"`, `BotSettingsController::getBotTranslations`). The Rust app renders. The fixture registers both.
- **The advanced settings form reads the wrong defaults**: `defaultAt12Hour` starts from the stored `defaultAtHour`, and `columns`
  starts from the first *format* option (`UserSettingsForm.vue`). The Rust port does not do this.

- **The Horizon dashboard** exists only in the PHP app. A user with `horizon_access` gets a "Horizon Dashboard" link in the user menu
  there, while the Rust app exposes `horizonAccess` (so the frontend knows about it) but has no dashboard page or route to open.

- **`/frontend/local-settings` answers 500 to a GET without a session.** The Rust app answers 200.
