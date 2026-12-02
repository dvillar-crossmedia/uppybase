use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("maintenance_windows", |table| {
            table.jsonb("recurrence").nullable();
        })
        .await
}
