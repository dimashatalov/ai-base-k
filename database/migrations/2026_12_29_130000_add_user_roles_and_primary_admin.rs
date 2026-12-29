use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("role").default("user");
            table.boolean("is_primary_admin").default(false);
        })
        .await?;

    tx.query(
        "UPDATE users SET email = lower(btrim(email)), role = 'administrator', \
         is_primary_admin = (lower(btrim(email)) = 'dimashatalov@gmail.com')",
    )
    .statement()
    .await?;

    tx.query("CREATE UNIQUE INDEX users_email_normalized_unique ON users (lower(btrim(email)))")
        .statement()
        .await?;
    tx.query(
        "CREATE UNIQUE INDEX users_single_primary_admin_unique ON users (is_primary_admin) \
         WHERE is_primary_admin = TRUE",
    )
    .statement()
    .await?;

    Ok(())
}
