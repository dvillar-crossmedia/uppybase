use laravel::inertia;
use serde_json::json;

/// Flashes a one-time message for the next page. The frontend translates `key`, so no wording lives here.
pub fn success(key: &str, name: &str) -> laravel::Result<()> {
    inertia::flash("toast", json!({ "kind": "success", "key": key, "name": name }))
}

pub fn error(key: &str, name: &str, detail: impl ToString) -> laravel::Result<()> {
    inertia::flash(
        "toast",
        json!({ "kind": "error", "key": key, "name": name, "detail": detail.to_string() }),
    )
}
