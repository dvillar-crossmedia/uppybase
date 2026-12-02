use laravel::model::create;
use laravel::str::Uuid;

use crate::models::MonitorEnvironment;

/// The id of the environment a person or API client names. A name nobody used before creates it; a blank one means none.
pub async fn resolve(name: Option<&str>) -> laravel::Result<Option<Uuid>> {
    let Some(name) = name.map(str::trim).filter(|name| !name.is_empty()) else {
        return Ok(None);
    };

    if let Some(environment) = named(name).await? {
        return Ok(Some(environment.id));
    }

    Ok(Some(create!(MonitorEnvironment { name }).await?.id))
}

/// The environment that already goes by this name, if any. Names are unique regardless of case.
pub async fn named(name: &str) -> laravel::Result<Option<MonitorEnvironment>> {
    let environments = MonitorEnvironment::all().await?;

    Ok(environments
        .into_iter()
        .find(|environment| is_same_name(&environment.name, name)))
}

fn is_same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}
