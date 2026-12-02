use laravel::cache;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::http::toast;
use crate::models::{Monitor, StatusPage};

#[laravel::input]
#[validate(authenticated)]
pub struct StatusPageForm {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(63), regex(r"\A[a-z0-9]+(-[a-z0-9]+)*\z"))]
    slug: String,
    #[validate(max_length(500))]
    description: Option<String>,
    #[serde(default)]
    published: bool,
    #[serde(default)]
    monitor_ids: Vec<Uuid>,
}

pub async fn index() -> laravel::Result<Page> {
    let pages = StatusPage::query()
        .with_count(StatusPage::monitors)
        .order_by(StatusPage::name.asc())
        .order_by(StatusPage::id.asc())
        .get()
        .await?;

    let pages: Vec<Value> = pages
        .iter()
        .map(|page| {
            json!({
                "id": page.id,
                "name": page.name,
                "slug": page.slug,
                "published": page.published,
                "monitors_count": page.monitors.count(),
            })
        })
        .collect();

    Ok(inertia::render("status-pages/Index", props! { pages }))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "status-pages/Create",
        props! {
            page => json!({ "name": "", "slug": "", "description": "", "published": true, "monitor_ids": [] }),
            monitors => monitor_options().await?,
        },
    ))
}

pub async fn store(Valid(form): Valid<StatusPageForm>) -> laravel::Result<Redirect> {
    form.ensure_slug_is_free(None).await?;

    let page = create!(StatusPage {
        name: &form.name,
        slug: &form.slug,
        description: form.description.clone(),
        published: form.published,
    })
    .await?;

    page.monitors().sync(&form.existing_monitor_ids().await?).await?;

    toast::success("status_page_created", &page.name)?;

    Ok(redirect!(index))
}

pub async fn edit(status_page: StatusPage) -> laravel::Result<Page> {
    let monitor_ids: Vec<Uuid> = status_page
        .monitors()
        .get()
        .await?
        .iter()
        .map(|monitor| monitor.id)
        .collect();

    Ok(inertia::render(
        "status-pages/Edit",
        props! {
            page => json!({
                "id": status_page.id,
                "name": status_page.name,
                "slug": status_page.slug,
                "description": status_page.description,
                "published": status_page.published,
                "monitor_ids": monitor_ids,
            }),
            monitors => monitor_options().await?,
        },
    ))
}

pub async fn update(mut status_page: StatusPage, Valid(form): Valid<StatusPageForm>) -> laravel::Result<Redirect> {
    form.ensure_slug_is_free(Some(status_page.id)).await?;

    update!(status_page {
        name: &form.name,
        slug: &form.slug,
        description: form.description.clone(),
        published: form.published,
    })
    .await?;

    status_page.monitors().sync(&form.existing_monitor_ids().await?).await?;
    cache::forget(&status_page.cache_key()).await?;

    toast::success("status_page_updated", &status_page.name)?;

    Ok(redirect!(index))
}

pub async fn destroy(status_page: StatusPage) -> laravel::Result<Redirect> {
    cache::forget(&status_page.cache_key()).await?;
    toast::success("status_page_deleted", &status_page.name)?;
    status_page.delete().await?;

    Ok(redirect!(index))
}

impl StatusPageForm {
    async fn ensure_slug_is_free(&self, own_id: Option<Uuid>) -> laravel::Result<()> {
        let holder = StatusPage::first_where(StatusPage::slug.eq(&self.slug)).await?;

        if holder.is_some_and(|page| Some(page.id) != own_id) {
            invalid!(slug => "This address is already used by another status page.");
        }

        Ok(())
    }

    // Ids of monitors deleted while the form was open are dropped instead of failing the save...
    async fn existing_monitor_ids(&self) -> laravel::Result<Vec<Uuid>> {
        Ok(Monitor::find_many(self.monitor_ids.clone())
            .await?
            .iter()
            .map(|monitor| monitor.id)
            .collect())
    }
}

pub async fn monitor_options() -> laravel::Result<Vec<Value>> {
    let monitors = Monitor::query()
        .order_by(Monitor::name.asc())
        .order_by(Monitor::id.asc())
        .get()
        .await?;

    Ok(monitors
        .iter()
        .map(|monitor| json!({ "id": monitor.id, "name": monitor.name, "kind": monitor.probe.kind() }))
        .collect())
}
