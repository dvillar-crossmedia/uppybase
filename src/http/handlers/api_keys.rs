use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::toast;
use crate::models::{ApiKey, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewApiKey {
    #[validate(required, max_length(255))]
    name: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let keys = ApiKey::query()
        .filter(ApiKey::user_id.eq(user.id))
        .order_by(ApiKey::created_at.desc())
        .order_by(ApiKey::id.desc())
        .get()
        .await?;

    Ok(inertia::render("settings/ApiKeys", props! { keys }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewApiKey>,
) -> laravel::Result<Redirect> {
    let token = ApiKey::generate_token();

    create!(ApiKey {
        user: &user,
        name: &form.name,
        token_hash: ApiKey::hash(&token),
        token_prefix: ApiKey::prefix(&token),
    })
    .await?;

    // The token exists only in this one response; afterwards only its hash is known...
    inertia::flash("apiKey", serde_json::json!({ "name": form.name, "token": token }))?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, api_key: ApiKey) -> laravel::Result<Redirect> {
    if api_key.user_id != user.id {
        return Err(laravel::abort(404));
    }

    toast::success("api_key_deleted", &api_key.name)?;
    api_key.delete().await?;

    Ok(redirect!(index))
}
