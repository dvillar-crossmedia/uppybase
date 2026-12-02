use laravel::pagination::CursorPaginator;
use laravel::prelude::*;

use crate::http::handlers::api::incidents::IncidentFilters;
use crate::models::{Incident, Monitor};

/// The monitor's incidents, newest first.
pub async fn index(
    monitor: Monitor,
    Query(filters): Query<IncidentFilters>,
) -> laravel::Result<Json<CursorPaginator<Incident>>> {
    Ok(Json(filters.page(Some(monitor.id)).await?))
}
