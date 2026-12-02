use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("monitor_environments", |table| {
            table.uuid("id").primary();
            table.string("name").length(32).unique();
        })
        .await?;

    // Deleting an environment only clears it from its monitors...
    tx.schema()
        .alter("monitors", |table| {
            table
                .foreign_uuid("environment_id")
                .nullable()
                .references("monitor_environments")
                .null_on_delete();
        })
        .await
}
