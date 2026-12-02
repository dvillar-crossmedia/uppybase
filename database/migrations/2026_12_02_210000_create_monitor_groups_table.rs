use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("monitor_groups", |table| {
            table.uuid("id").primary();
            table.string("name").length(64).unique();
        })
        .await?;

    // Deleting a group only ungroups its monitors...
    tx.schema()
        .alter("monitors", |table| {
            table
                .foreign_uuid("group_id")
                .nullable()
                .references("monitor_groups")
                .null_on_delete();
        })
        .await
}
