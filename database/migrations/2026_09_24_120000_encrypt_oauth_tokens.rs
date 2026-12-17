use laravel::db::{self, Transaction};
use laravel::crypt;

#[derive(db::FromRow)]
struct Tokens {
    id: i64,
    access_token: Option<String>,
    refresh_token: Option<String>,
}

fn encrypted(value: Option<&String>) -> laravel::Result<Option<String>> {
    match value {
        Some(value) if crypt::decrypt_string(value).is_err() => Ok(Some(crypt::encrypt_string(value)?)),
        value => Ok(value.cloned()),
    }
}

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for table in ["discord_users", "crowdin_users"] {
        tx.schema()
            .alter(table, |table| {
                table.text("access_token").nullable().change();
                table.text("refresh_token").nullable().change();
            })
            .await?;
    }

    let discord = tx
        .query("SELECT id, access_token, refresh_token FROM discord_users")
        .select_as::<Tokens>()
        .await?;
    for row in discord {
        let (id, access, refresh) = (row.id, encrypted(row.access_token.as_ref())?, encrypted(row.refresh_token.as_ref())?);
        if (&access, &refresh) != (&row.access_token, &row.refresh_token) {
            db::query!(tx, "UPDATE discord_users SET access_token = {access}, refresh_token = {refresh} WHERE id = {id}")
                .update()
                .await?;
        }
    }

    let crowdin = tx
        .query("SELECT id, access_token, refresh_token FROM crowdin_users")
        .select_as::<Tokens>()
        .await?;
    for row in crowdin {
        let (id, access, refresh) = (row.id, encrypted(row.access_token.as_ref())?, encrypted(row.refresh_token.as_ref())?);
        if (&access, &refresh) != (&row.access_token, &row.refresh_token) {
            db::query!(tx, "UPDATE crowdin_users SET access_token = {access}, refresh_token = {refresh} WHERE id = {id}")
                .update()
                .await?;
        }
    }

    Ok(())
}
