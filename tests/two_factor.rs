use app::models::{ApiKey, User};
use app::support::two_factor;
use data_encoding::BASE32_NOPAD;
use laravel::model::create;
use laravel::rate_limit::TooManyAttempts;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

const SECRET: &str = "JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP";
const NOW: i64 = 1_800_000_000;

fn code(seconds: i64) -> String {
    let key = BASE32_NOPAD.decode(SECRET.as_bytes()).unwrap();

    format!("{:06}", two_factor::code_at(&key, seconds.div_euclid(30)))
}

fn at(seconds: i64) -> Timestamp {
    Timestamp::from_second(seconds).unwrap()
}

async fn protected_user() -> laravel::Result<User> {
    create!(User::factory().with_two_factor(SECRET, &["aaaaa-bbbbb", "ccccc-ddddd"]) { password: "password" }).await
}

async fn log_in(app: &Application, user: &User, remember: &str) -> TestResponse {
    app.post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "password"),
            ("remember", remember),
        ])
        .await
}

#[test]
fn codes_match_the_rfc_6238_test_vectors() {
    let key = b"12345678901234567890";

    // RFC 6238, appendix B, lists eight digits; authenticator apps show the last six...
    for (seconds, expected) in [
        (59, 287_082),
        (1_111_111_109, 81_804),
        (1_111_111_111, 50_471),
        (1_234_567_890, 5_924),
        (2_000_000_000, 279_037),
        (20_000_000_000, 353_130),
    ] {
        assert_eq!(two_factor::code_at(key, seconds / 30), expected, "at {seconds}");
    }
}

#[test]
fn adjacent_steps_are_accepted_and_used_steps_are_not() {
    let step = NOW / 30;

    assert_eq!(two_factor::verify(SECRET, &code(NOW), at(NOW), None), Some(step));
    assert_eq!(
        two_factor::verify(SECRET, &code(NOW - 30), at(NOW), None),
        Some(step - 1)
    );
    assert_eq!(
        two_factor::verify(SECRET, &code(NOW + 30), at(NOW), None),
        Some(step + 1)
    );
    assert_eq!(two_factor::verify(SECRET, &code(NOW - 60), at(NOW), None), None);
    assert_eq!(two_factor::verify(SECRET, &code(NOW + 60), at(NOW), None), None);
    assert_eq!(two_factor::verify(SECRET, &code(NOW), at(NOW), Some(step)), None);
    assert_eq!(two_factor::verify(SECRET, "12345", at(NOW), None), None);

    // Computed independently with Python's hmac and base64.b32decode...
    assert_eq!(code(NOW), "877905");
    assert_eq!(two_factor::verify(SECRET, "877 905", at(NOW), None), Some(step));
}

#[test]
fn the_qr_code_carries_an_otpauth_link() {
    let uri = two_factor::otpauth_uri("uppy base", "ops+1@example.com", SECRET);

    assert_eq!(
        uri,
        format!(
            "otpauth://totp/uppy%20base:ops%2B1%40example%2Ecom?secret={SECRET}&issuer=uppy%20base&algorithm=SHA1&digits=6&period=30"
        )
    );
    assert!(
        two_factor::qr_code(&uri)
            .unwrap()
            .starts_with("data:image/svg+xml;base64,")
    );
    assert_eq!(two_factor::new_secret().len(), 32);
}

#[laravel::test]
async fn enabling_requires_a_valid_code_and_shows_recovery_codes_once(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().viewer().create().await?;

    app.get("/settings/security")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/Security")
        .equals("two_factor.enabled", false);

    app.post("/settings/security/two-factor")
        .acting_as(&user)
        .follow_redirects()
        .await
        .assert_inertia()
        .has_flash("twoFactorSetup.secret")
        .has_flash("twoFactorSetup.qr_code")
        .satisfies("two_factor.enabled", |enabled: bool| !enabled);

    let pending = User::find_or_fail(user.id).await?;
    let secret = pending.two_factor_secret.clone().unwrap().into_inner();
    assert!(!pending.has_two_factor());

    let key = BASE32_NOPAD.decode(secret.as_bytes()).unwrap();
    let valid = format!("{:06}", two_factor::code_at(&key, NOW.div_euclid(30)));
    let wrong = ["000000", "111111"]
        .into_iter()
        .find(|code| two_factor::verify(&secret, code, at(NOW), None).is_none())
        .unwrap();

    app.post("/settings/security/two-factor/confirmation")
        .acting_as(&pending)
        .json(json!({ "code": wrong }))
        .await
        .assert_invalid(&["code"]);
    assert!(!User::find_or_fail(user.id).await?.has_two_factor());

    let confirmed = app
        .post("/settings/security/two-factor/confirmation")
        .acting_as(&pending)
        .json(json!({ "code": valid }))
        .await;
    confirmed.assert_redirect_to("/settings/security");

    let enabled = User::find_or_fail(user.id).await?;
    assert!(enabled.has_two_factor());
    assert_eq!(enabled.two_factor_recovery_codes.as_ref().unwrap().len(), 8);

    app.get("/settings/security")
        .acting_as(&enabled)
        .with_cookies_from(&confirmed)
        .await
        .assert_inertia()
        .has_flash("recoveryCodes")
        .equals("two_factor.enabled", true)
        .equals("two_factor.recovery_codes_left", 8)
        .missing("two_factor.secret")
        .missing("two_factor.recovery_codes");

    app.get("/settings/security")
        .acting_as(&enabled)
        .await
        .assert_inertia()
        .missing_flash("recoveryCodes");

    Ok(())
}

#[laravel::test]
async fn secrets_are_encrypted_at_rest_and_never_serialized(app: Application) -> laravel::Result<()> {
    let admin = protected_user().await?;

    let stored: String = laravel::db::table("users")
        .filter(laravel::db::col("id").eq(admin.id))
        .value("two_factor_secret")
        .await?
        .unwrap();
    assert!(!stored.contains(SECRET));

    app.get("/settings/team")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has("users.0.two_factor_confirmed_at")
        .missing("users.0.two_factor_secret")
        .missing("users.0.two_factor_recovery_codes")
        .missing("users.0.two_factor_last_step");

    app.get("/")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .missing("auth.user.two_factor_secret");

    Ok(())
}

#[laravel::test]
async fn logging_in_without_two_factor_is_unchanged(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    log_in(&app, &user, "0")
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn logging_in_with_two_factor_needs_a_code(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = protected_user().await?;

    let pending = log_in(&app, &user, "0").await;
    pending.assert_redirect_to("/two-factor-challenge").assert_guest();

    app.get("/")
        .with_cookies_from(&pending)
        .await
        .assert_redirect_to("/login");
    app.get("/two-factor-challenge")
        .with_cookies_from(&pending)
        .await
        .assert_inertia()
        .component("auth/TwoFactorChallenge");

    app.post("/two-factor-challenge")
        .with_cookies_from(&pending)
        .form([("code", code(NOW).as_str())])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user)
        .assert_cookie_missing("remember_web");

    Ok(())
}

#[laravel::test]
async fn the_remember_choice_carries_through_the_second_step(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = protected_user().await?;

    let pending = log_in(&app, &user, "1").await;
    pending.assert_cookie_missing("remember_web");

    app.post("/two-factor-challenge")
        .with_cookies_from(&pending)
        .form([("code", code(NOW + 30).as_str())])
        .await
        .assert_authenticated_as(&user)
        .assert_cookie_present("remember_web");

    Ok(())
}

#[laravel::test]
async fn the_challenge_is_not_available_without_a_correct_password(app: Application) -> laravel::Result<()> {
    let user = protected_user().await?;

    app.get("/two-factor-challenge").await.assert_redirect_to("/login");
    app.post("/two-factor-challenge")
        .form([("code", code(laravel::now().timestamp().as_second()).as_str())])
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn wrong_codes_are_rejected_and_throttled_with_the_password(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = protected_user().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong")])
        .await
        .assert_invalid(&["email"]);
    let pending = log_in(&app, &user, "0").await;

    for _ in 0..4 {
        app.post("/two-factor-challenge")
            .with_cookies_from(&pending)
            .form([("code", "000000")])
            .await
            .assert_invalid(&["code"])
            .assert_guest();
    }

    app.post("/two-factor-challenge")
        .with_cookies_from(&pending)
        .form([("code", code(NOW).as_str())])
        .await
        .assert_status(429)
        .assert_error::<TooManyAttempts>()
        .assert_guest();

    // Logging in again with the right password does not reset the counter...
    log_in(&app, &user, "0").await.assert_status(429);

    Ok(())
}

#[laravel::test]
async fn a_code_cannot_be_used_twice(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = protected_user().await?;

    let first = log_in(&app, &user, "0").await;
    app.post("/two-factor-challenge")
        .with_cookies_from(&first)
        .form([("code", code(NOW).as_str())])
        .await
        .assert_authenticated_as(&user);

    let second = log_in(&app, &user, "0").await;
    app.post("/two-factor-challenge")
        .with_cookies_from(&second)
        .form([("code", code(NOW).as_str())])
        .await
        .assert_invalid(&["code"])
        .assert_guest();
    app.post("/two-factor-challenge")
        .with_cookies_from(&second)
        .form([("code", code(NOW - 30).as_str())])
        .await
        .assert_invalid(&["code"]);

    app.travel(30.seconds());
    app.post("/two-factor-challenge")
        .with_cookies_from(&second)
        .form([("code", code(NOW + 30).as_str())])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_recovery_code_works_once(app: Application) -> laravel::Result<()> {
    let user = protected_user().await?;

    let first = log_in(&app, &user, "0").await;
    app.post("/two-factor-challenge")
        .with_cookies_from(&first)
        .form([("code", " CCCCC-DDDDD ")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    let left = User::find_or_fail(user.id)
        .await?
        .two_factor_recovery_codes
        .unwrap()
        .into_inner();
    assert_eq!(left, vec!["aaaaa-bbbbb".to_owned()]);

    let second = log_in(&app, &user, "0").await;
    app.post("/two-factor-challenge")
        .with_cookies_from(&second)
        .form([("code", "ccccc-ddddd")])
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_pending_login_expires(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = protected_user().await?;

    let pending = log_in(&app, &user, "0").await;

    app.travel(6.minutes());
    let late = laravel::now().timestamp().as_second();

    app.get("/two-factor-challenge")
        .with_cookies_from(&pending)
        .await
        .assert_redirect_to("/login");
    app.post("/two-factor-challenge")
        .with_cookies_from(&pending)
        .form([("code", code(late).as_str())])
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn turning_it_off_and_new_recovery_codes_need_the_password(app: Application) -> laravel::Result<()> {
    let user = protected_user().await?;

    app.post("/settings/security/recovery-codes")
        .acting_as(&user)
        .json(json!({ "password": "wrong" }))
        .await
        .assert_invalid(&["password"]);

    app.post("/settings/security/recovery-codes")
        .acting_as(&user)
        .json(json!({ "password": "password" }))
        .follow_redirects()
        .await
        .assert_inertia()
        .has_flash("recoveryCodes");

    let codes = User::find_or_fail(user.id)
        .await?
        .two_factor_recovery_codes
        .unwrap()
        .into_inner();
    assert_eq!(codes.len(), 8);
    assert!(!codes.contains(&"aaaaa-bbbbb".to_owned()));

    app.delete("/settings/security/two-factor")
        .acting_as(&user)
        .json(json!({ "password": "wrong" }))
        .await
        .assert_invalid(&["password"]);
    assert!(User::find_or_fail(user.id).await?.has_two_factor());

    app.delete("/settings/security/two-factor")
        .acting_as(&user)
        .json(json!({ "password": "password" }))
        .await
        .assert_redirect_to("/settings/security");

    let disabled = User::find_or_fail(user.id).await?;
    assert!(!disabled.has_two_factor());
    assert!(disabled.two_factor_secret.is_none());
    assert!(disabled.two_factor_recovery_codes.is_none());

    log_in(&app, &user, "0").await.assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn admins_can_reset_someone_elses_two_factor(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let viewer = create!(User::factory().viewer().with_two_factor(SECRET, &["aaaaa-bbbbb"]) {}).await?;
    let url = format!("/settings/team/{}/two-factor", admin.id);

    app.delete(format!("/settings/team/{}/two-factor", viewer.id))
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.delete(&url).acting_as(&viewer).await.assert_forbidden();
    assert!(User::find_or_fail(viewer.id).await?.has_two_factor());

    app.delete(format!("/settings/team/{}/two-factor", viewer.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/settings/team");
    assert!(!User::find_or_fail(viewer.id).await?.has_two_factor());

    Ok(())
}

#[laravel::test]
async fn api_keys_are_not_affected(app: Application) -> laravel::Result<()> {
    let user = protected_user().await?;
    let token = ApiKey::generate_token();
    create!(ApiKey {
        user: &user,
        name: "CI",
        token_hash: ApiKey::hash(&token),
        token_prefix: ApiKey::prefix(&token),
    })
    .await?;

    app.get("/api/v1/monitors").token(&token).await.assert_ok();

    Ok(())
}
