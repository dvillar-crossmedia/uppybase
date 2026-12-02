use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("incidents", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("monitor_id").constrained().cascade_on_delete();
            table.text("cause").nullable();
            table.timestamp("started_at");
            table.timestamp("resolved_at").nullable();
            table.timestamp("reminded_at").nullable();

            table.index(["monitor_id", "started_at"]);
        })
        .await?;

    tx.schema()
        .create("notification_channels", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.string("kind");
            table.text("config");
            table.boolean("enabled").default(true);
            table.timestamps();
        })
        .await
}
