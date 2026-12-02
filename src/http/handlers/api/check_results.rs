use laravel::prelude::*;

use crate::models::{CheckResult, Monitor};

#[laravel::query]
pub struct ResultsQuery {
    #[default = 50]
    #[validate(between(1, 500))]
    limit: u64,
}

/// The monitor's most recent check results, newest first.
pub async fn index(monitor: Monitor, Query(query): Query<ResultsQuery>) -> laravel::Result<Json<Vec<CheckResult>>> {
    let results = monitor
        .check_results()
        .order_by(CheckResult::checked_at.desc())
        .order_by(CheckResult::id.desc())
        .limit(query.limit)
        .get()
        .await?;

    Ok(Json(results))
}
