use laravel::model::create;
use laravel::queue::{Queueable, job};
use laravel::time::civil::Date;

use crate::models::PageView;
use crate::support::browsers::Client;

/// Counts one visit of a page
#[derive(Queueable)]
pub struct RecordPageView {
    pub route_name: String,
    pub locale: Option<String>,
    pub client: Client,
}

#[job]
impl RecordPageView {
    async fn handle(self) -> laravel::Result<()> {
        let now = laravel::now();
        let today: Date = now.in_tz("UTC")?.date();

        create!(PageView {
            route_name: Some(self.route_name),
            locale: self.locale,
            date: today,
            is_crawler: self.client.is_crawler(now.timestamp().as_second()),
            ..
        })
        .await?;

        Ok(())
    }
}
