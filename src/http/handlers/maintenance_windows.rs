use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::status_pages;
use crate::http::handlers::status_pages::monitor_options;
use crate::http::toast;
use crate::models::{MaintenanceWindow, Monitor};

#[laravel::input]
#[validate(authenticated)]
pub struct MaintenanceWindowForm {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(max_length(2000))]
    description: Option<String>,
    #[validate(required, label = "start time")]
    starts_at: Timestamp,
    #[validate(required, after(starts_at), label = "end time")]
    ends_at: Timestamp,
    #[serde(default)]
    all_monitors: bool,
    #[serde(default)]
    monitor_ids: Vec<Uuid>,
}

pub async fn index() -> laravel::Result<Page> {
    let windows = MaintenanceWindow::query()
        .with(MaintenanceWindow::monitors)
        .order_by(MaintenanceWindow::starts_at.desc())
        .order_by(MaintenanceWindow::id.desc())
        .get()
        .await?;

    let windows: Vec<Value> = windows.iter().map(summarize).collect();

    Ok(inertia::render("maintenance/Index", props! { windows }))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "maintenance/Create",
        props! {
            window => json!({
                "title": "",
                "description": "",
                "starts_at": null,
                "ends_at": null,
                "all_monitors": false,
                "monitor_ids": [],
            }),
            monitors => monitor_options().await?,
        },
    ))
}

pub async fn store(Valid(form): Valid<MaintenanceWindowForm>) -> laravel::Result<Redirect> {
    let monitor_ids = form.covered_monitor_ids().await?;

    let window = create!(MaintenanceWindow {
        title: &form.title,
        description: form.description.clone(),
        starts_at: form.starts_at,
        ends_at: form.ends_at,
        all_monitors: form.all_monitors,
    })
    .await?;

    window.monitors().sync(&monitor_ids).await?;
    status_pages::forget_all().await?;

    toast::success("maintenance_created", &window.title)?;

    Ok(redirect!(index))
}

pub async fn edit(maintenance_window: MaintenanceWindow) -> laravel::Result<Page> {
    let monitor_ids: Vec<Uuid> = maintenance_window
        .monitors()
        .get()
        .await?
        .iter()
        .map(|monitor| monitor.id)
        .collect();

    Ok(inertia::render(
        "maintenance/Edit",
        props! {
            window => json!({
                "id": maintenance_window.id,
                "title": maintenance_window.title,
                "description": maintenance_window.description,
                "starts_at": maintenance_window.starts_at,
                "ends_at": maintenance_window.ends_at,
                "all_monitors": maintenance_window.all_monitors,
                "monitor_ids": monitor_ids,
            }),
            monitors => monitor_options().await?,
        },
    ))
}

pub async fn update(
    mut maintenance_window: MaintenanceWindow,
    Valid(form): Valid<MaintenanceWindowForm>,
) -> laravel::Result<Redirect> {
    let monitor_ids = form.covered_monitor_ids().await?;

    update!(maintenance_window {
        title: &form.title,
        description: form.description.clone(),
        starts_at: form.starts_at,
        ends_at: form.ends_at,
        all_monitors: form.all_monitors,
    })
    .await?;

    maintenance_window.monitors().sync(&monitor_ids).await?;
    status_pages::forget_all().await?;

    toast::success("maintenance_updated", &maintenance_window.title)?;

    Ok(redirect!(index))
}

pub async fn destroy(maintenance_window: MaintenanceWindow) -> laravel::Result<Redirect> {
    toast::success("maintenance_deleted", &maintenance_window.title)?;
    maintenance_window.delete().await?;
    status_pages::forget_all().await?;

    Ok(redirect!(index))
}

impl MaintenanceWindowForm {
    // A window over all monitors keeps no list, so monitors added later are covered too...
    async fn covered_monitor_ids(&self) -> laravel::Result<Vec<Uuid>> {
        if self.all_monitors {
            return Ok(Vec::new());
        }

        let ids: Vec<Uuid> = Monitor::find_many(self.monitor_ids.clone())
            .await?
            .iter()
            .map(|monitor| monitor.id)
            .collect();

        if ids.is_empty() {
            invalid!(monitor_ids => "Choose at least one monitor, or cover all of them.");
        }

        Ok(ids)
    }
}

fn summarize(window: &MaintenanceWindow) -> Value {
    let state = if window.is_active() {
        "active"
    } else if window.is_past() {
        "past"
    } else {
        "upcoming"
    };
    let monitors: Vec<&str> = window.monitors.iter().map(|monitor| monitor.name.as_str()).collect();

    json!({
        "id": window.id,
        "title": window.title,
        "description": window.description,
        "starts_at": window.starts_at,
        "ends_at": window.ends_at,
        "all_monitors": window.all_monitors,
        "monitors": monitors,
        "state": state,
    })
}
