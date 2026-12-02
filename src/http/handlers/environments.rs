use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::environments;
use crate::http::toast;
use crate::models::MonitorEnvironment;

#[laravel::input]
#[validate(authenticated)]
pub struct EnvironmentForm {
    #[validate(required, max_length(32))]
    name: String,
}

pub async fn index() -> laravel::Result<Page> {
    let environments = MonitorEnvironment::query()
        .with_count(MonitorEnvironment::monitors)
        .order_by(MonitorEnvironment::name.asc())
        .order_by(MonitorEnvironment::id.asc())
        .get()
        .await?;

    let environments: Vec<Value> = environments
        .iter()
        .map(|environment| {
            json!({
                "id": environment.id,
                "name": environment.name,
                "monitors_count": environment.monitors.count(),
            })
        })
        .collect();

    Ok(inertia::render("settings/Environments", props! { environments }))
}

pub async fn update(
    mut monitor_environment: MonitorEnvironment,
    Valid(form): Valid<EnvironmentForm>,
) -> laravel::Result<Redirect> {
    let name = form.name.trim();

    if environments::named(name)
        .await?
        .is_some_and(|environment| environment.id != monitor_environment.id)
    {
        invalid!(name => "Another environment already has this name.");
    }

    update!(monitor_environment { name }).await?;

    toast::success("environment_updated", &monitor_environment.name)?;

    Ok(redirect!(index))
}

/// Its monitors keep running untouched; they only lose the environment.
pub async fn destroy(monitor_environment: MonitorEnvironment) -> laravel::Result<Redirect> {
    toast::success("environment_deleted", &monitor_environment.name)?;
    monitor_environment.delete().await?;

    Ok(redirect!(index))
}
