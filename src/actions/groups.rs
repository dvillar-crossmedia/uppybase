use laravel::model::create;
use laravel::str::Uuid;

use crate::models::{DisplayStatus, MonitorGroup};

/// The id of the group a person or API client names. A name nobody used before creates the group; a blank one means none.
pub async fn resolve(name: Option<&str>) -> laravel::Result<Option<Uuid>> {
    let Some(name) = name.map(str::trim).filter(|name| !name.is_empty()) else {
        return Ok(None);
    };

    if let Some(group) = named(name).await? {
        return Ok(Some(group.id));
    }

    Ok(Some(create!(MonitorGroup { name }).await?.id))
}

/// The group that already goes by this name, if any. Names are unique regardless of case.
pub async fn named(name: &str) -> laravel::Result<Option<MonitorGroup>> {
    let groups = MonitorGroup::all().await?;

    Ok(groups.into_iter().find(|group| is_same_name(&group.name, name)))
}

/// A group reads as its most alarming member. Paused and pending members only set the tone when no member says more.
pub fn status(members: impl IntoIterator<Item = DisplayStatus>) -> DisplayStatus {
    members.into_iter().max().unwrap_or(DisplayStatus::Pending)
}

fn is_same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}
