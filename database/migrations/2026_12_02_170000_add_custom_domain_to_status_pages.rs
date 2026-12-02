use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("status_pages", |table| {
            table.string("custom_domain").nullable().unique();
        })
        .await
}
