use laravel::console::{Console, command};
use laravel::db;
use laravel::time::civil::Date;

/// Sums the visits of the last days into one row for each page, language and kind of visitor...
#[command("analytics:compress-page-views")]
async fn compress_page_views(console: &mut Console) -> laravel::Result<()> {
    let now = laravel::now();
    let today = now.in_tz("UTC")?.date();

    for days_back in 0..=2 {
        let date = today.checked_sub(laravel::time::Span::new().days(days_back))?;
        let total = compress_day(date).await?;
        console.info(format!("{date}: {total} page views"));
    }

    Ok(())
}

/// Replaces the rows of a day with their sums, and answers how many visits the day had
pub async fn compress_day(date: Date) -> laravel::Result<i64> {
    let day = date.to_string();

    db::transaction(async |_| {
        let total = db::query!("SELECT COALESCE(SUM(amount), 0)::bigint FROM page_views WHERE date = {day}::date")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);

        db::query!(
            "WITH removed AS (DELETE FROM page_views WHERE date = {day}::date RETURNING route_name, locale, is_crawler, amount)
             INSERT INTO page_views (id, route_name, locale, amount, date, is_crawler)
             SELECT gen_random_uuid(), route_name, locale, SUM(amount)::bigint, {day}::date, is_crawler
             FROM removed GROUP BY route_name, locale, is_crawler"
        )
        .insert()
        .await?;

        Ok(total)
    })
    .await
}
