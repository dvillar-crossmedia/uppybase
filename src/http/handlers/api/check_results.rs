use laravel::prelude::*;

use crate::models::{CheckResult, Monitor};

#[laravel::query]
pub struct ResultsQuery {
    /// Deprecated: asks for the first page as a bare list, as the endpoint answered before it was paginated.
    limit: Option<u64>,
    #[default = 50]
    #[validate(between(1, 200))]
    per_page: u64,
}

/// The monitor's check results, newest first.
pub async fn index(monitor: Monitor, Query(query): Query<ResultsQuery>) -> laravel::Result<Response> {
    let results = monitor
        .check_results()
        .order_by(CheckResult::checked_at.desc())
        .order_by(CheckResult::id.desc());

    if let Some(limit) = query.limit {
        return Ok(Json(results.limit(limit.clamp(1, 500)).get().await?).into_response());
    }

    let page = results.cursor_paginate(query.per_page).await?.with_query_string();

    Ok(Json(page).into_response())
}
