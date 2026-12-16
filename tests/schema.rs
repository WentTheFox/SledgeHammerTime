use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn every_timestamp_column_has_a_time_zone(_app: Application) {
    #[derive(db::FromRow)]
    struct Column {
        name: String,
    }

    let ambiguous = db::query!(
        "SELECT table_name || '.' || column_name AS name FROM information_schema.columns
         WHERE table_schema = current_schema() AND data_type = 'timestamp without time zone'
         ORDER BY name"
    )
    .select_as::<Column>()
    .await
    .unwrap();

    let names: Vec<String> = ambiguous.into_iter().map(|column| column.name).collect();
    assert!(
        names.is_empty(),
        "these columns are `timestamp without time zone`, which is what `table.timestamp()` creates; \
         convert them to `timestamptz` in the migration that adds them: {names:#?}"
    );
}
