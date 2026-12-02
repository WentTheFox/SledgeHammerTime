mod analytics;
mod bot_token;
mod crowdin;
mod inspire;
mod telemetry;
mod webhook_deliveries;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("crowdin:fetch-translators").hourly();
    schedule.command("telemetry:calculate-usage").hourly();
    schedule.command("analytics:compress-page-views").daily();
    schedule.command("webhooks:compress-deliveries").daily();
}
