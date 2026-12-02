use app::mail::ResetPassword;
use app::models::User;
use laravel::mail::{self, MailFake};
use laravel::model::create;
use laravel::rate_limit::TooManyAttempts;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_forgot_password_page_renders(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;

    app.get("/forgot-password")
        .await
        .assert_inertia()
        .component("auth/ForgotPassword");

    Ok(())
}

#[laravel::test]
async fn known_and_unknown_addresses_get_the_same_answer(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { name: "Taylor", email: "taylor@example.com" }).await?;

    for email in ["Taylor@Example.com", "nobody@example.com"] {
        app.post("/forgot-password")
            .form([("email", email)])
            .follow_redirects()
            .await
            .assert_inertia()
            .component("auth/ForgotPassword")
            .flash("resetLinkSent", true);
    }

    mail.assert_queued_times::<ResetPassword>(1);
    mail.assert_queued_where::<ResetPassword>(|queued| {
        queued.has_to(&user.email)
            && queued.mailable().name == "Taylor"
            && queued.mailable().url.starts_with("http")
            && queued.mailable().url.contains("/reset-password/")
            && queued.text().is_some_and(|text| text.contains("60 minutes"))
            && queued.html().is_some_and(|html| {
                html.contains("Hi Taylor") && html.contains(&queued.mailable().url) && html.contains("60 minutes")
            })
    });

    Ok(())
}

#[laravel::test]
async fn requesting_links_is_throttled(app: Application) -> laravel::Result<()> {
    for _ in 0..5 {
        app.post("/forgot-password")
            .form([("email", "nobody@example.com")])
            .await
            .assert_redirect_to("/forgot-password");
    }

    app.post("/forgot-password")
        .form([("email", "nobody@example.com")])
        .await
        .assert_status(429)
        .assert_error::<TooManyAttempts>();

    Ok(())
}

#[laravel::test]
async fn a_reset_sets_the_new_password_and_spends_the_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { password: "old-password" }).await?;
    let token = request_token(&app, &mail, &user).await;

    app.get(format!("/reset-password/{token}?email={}", user.email))
        .await
        .assert_inertia()
        .component("auth/ResetPassword")
        .equals("token", token.as_str())
        .equals("email", user.email.as_str())
        .equals("expired", false);

    app.post("/reset-password")
        .form(reset_form(&token, &user.email))
        .await
        .assert_redirect_to("/login");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "old-password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    app.post("/reset-password")
        .form(reset_form(&token, &user.email))
        .await
        .assert_invalid(&["email"]);
    app.get(format!("/reset-password/{token}?email={}", user.email))
        .await
        .assert_inertia()
        .equals("expired", true);

    Ok(())
}

#[laravel::test]
async fn an_expired_or_wrong_link_is_rejected(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { password: "old-password" }).await?;
    let token = request_token(&app, &mail, &user).await;

    app.post("/reset-password")
        .form(reset_form("not-the-token", &user.email))
        .await
        .assert_invalid(&["email"]);

    app.travel(61.minutes());

    app.get(format!("/reset-password/{token}?email={}", user.email))
        .await
        .assert_inertia()
        .equals("expired", true);
    app.post("/reset-password")
        .form(reset_form(&token, &user.email))
        .await
        .assert_invalid(&["email"]);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "old-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_reset_signs_out_other_sessions(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { password: "old-password" }).await?;

    let signed_in = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "old-password")])
        .await;
    app.get("/").with_cookies_from(&signed_in).await.assert_ok();

    let token = request_token(&app, &mail, &user).await;
    app.post("/reset-password")
        .form(reset_form(&token, &user.email))
        .await
        .assert_redirect_to("/login");

    app.get("/")
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn a_reset_does_not_skip_two_factor_authentication(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory()
        .with_two_factor("JBSWY3DPEHPK3PXP", &["recovery-code"])
        .create()
        .await?;
    let token = request_token(&app, &mail, &user).await;

    app.post("/reset-password")
        .form(reset_form(&token, &user.email))
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_redirect_to("/two-factor-challenge")
        .assert_guest();

    Ok(())
}

async fn request_token(app: &Application, mail: &MailFake, user: &User) -> String {
    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect_to("/forgot-password");

    let queued = mail.queued::<ResetPassword>();
    let url = &queued.last().expect("a reset link was queued").mailable().url;
    let path = url.split("/reset-password/").nth(1).unwrap();

    path.split('?').next().unwrap().to_string()
}

fn reset_form<'a>(token: &'a str, email: &'a str) -> [(&'a str, &'a str); 4] {
    [
        ("token", token),
        ("email", email),
        ("password", "new-password"),
        ("password_confirmation", "new-password"),
    ]
}
