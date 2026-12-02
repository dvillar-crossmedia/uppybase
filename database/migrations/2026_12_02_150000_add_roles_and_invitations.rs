use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("role").default("viewer");
        })
        .await?;

    // Everyone who already has an account got it through first-run setup or a seeder, before roles existed...
    db::query!("UPDATE users SET role = 'admin'").update().await?;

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
