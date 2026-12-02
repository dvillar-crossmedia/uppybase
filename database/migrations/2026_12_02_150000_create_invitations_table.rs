use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("invitations", |table| {
            table.uuid("id").primary();
            table.string("email").unique();
            table.string("role");
            table.string("token_hash").length(64).unique();
            table.timestamp("expires_at");
            table.timestamps();
        })
        .await
}
