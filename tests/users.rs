use app::mail::TeamInvitation;
use app::models::{Invitation, Role, User};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_team_page_lists_people_and_open_invitations(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { name: "Abigail" }).await?;
    create!(User::factory().viewer() { name: "Taylor" }).await?;
    create!(Invitation {
        email: "new@example.com",
        role: Role::Viewer,
        token_hash: Invitation::hash("open"),
        expires_at: laravel::now().plus(1.day()),
    })
    .await?;
    create!(Invitation {
        email: "late@example.com",
        role: Role::Viewer,
        token_hash: Invitation::hash("expired"),
        expires_at: laravel::now().minus(1.day()),
    })
    .await?;

    app.get("/settings/team")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("settings/Team")
        .has_count("users", 2)
        .equals("users.1.role", "viewer")
        .missing("users.0.password")
        .has_count("invitations", 1)
        .equals("invitations.0.email", "new@example.com")
        .missing("invitations.0.token_hash");

    Ok(())
}

#[laravel::test]
async fn an_invitation_can_be_accepted_once(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.post("/settings/invitations")
        .acting_as(&admin)
        .json(json!({ "email": "New@Example.com", "role": "viewer" }))
        .await
        .assert_redirect_to("/settings/team");

    let invitation = Invitation::query().first_or_fail().await?;
    assert_eq!(invitation.email, "new@example.com");
    assert_eq!(invitation.token_hash.len(), 64);

    // The token only ever leaves the server in the flash, so the test plants a known one.
    let token = "known-token";
    Invitation::query()
        .filter(Invitation::id.eq(invitation.id))
        .update()
        .token_hash(Invitation::hash(token))
        .await?;
    let url = format!("/join/{token}");

    app.get(&url)
        .await
        .assert_inertia()
        .component("auth/AcceptInvitation")
        .equals("email", "new@example.com");

    app.post(&url)
        .form([
            ("name", "Taylor"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_to("/");

    let user = User::query()
        .filter(User::email.eq("new@example.com"))
        .first_or_fail()
        .await?;
    assert_eq!(user.name, "Taylor");
    assert_eq!(user.role, Role::Viewer);
    app.assert_database_count("invitations", 0).await;

    app.get(&url).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn unknown_and_expired_invitations_are_not_found(app: Application) -> laravel::Result<()> {
    create!(Invitation {
        email: "late@example.com",
        role: Role::Admin,
        token_hash: Invitation::hash("expired"),
        expires_at: laravel::now().minus(1.minute()),
    })
    .await?;

    app.get("/join/expired").await.assert_not_found();
    app.get("/join/nope").await.assert_not_found();
    app.post("/join/expired")
        .form([
            ("name", "A"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_not_found();

    app.assert_database_count("users", 0).await;

    Ok(())
}

#[laravel::test]
async fn existing_members_cannot_be_invited_and_a_new_invite_replaces_the_old(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.post("/settings/invitations")
        .acting_as(&admin)
        .json(json!({ "email": admin.email, "role": "viewer" }))
        .await
        .assert_invalid(&["email"]);

    for role in ["viewer", "admin"] {
        app.post("/settings/invitations")
            .acting_as(&admin)
            .json(json!({ "email": "new@example.com", "role": role }))
            .await
            .assert_redirect();
    }

    app.assert_database_count("invitations", 1).await;
    assert_eq!(Invitation::query().first_or_fail().await?.role, Role::Admin);

    let invitation = Invitation::query().first_or_fail().await?;
    app.delete(format!("/settings/invitations/{}", invitation.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/settings/team");
    app.assert_database_count("invitations", 0).await;

    Ok(())
}

#[laravel::test]
async fn roles_can_change_but_one_admin_always_remains(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let viewer = User::factory().viewer().create().await?;

    app.put(format!("/settings/team/{}", admin.id))
        .acting_as(&admin)
        .json(json!({ "role": "viewer" }))
        .await
        .assert_invalid(&["role"]);

    app.put(format!("/settings/team/{}", viewer.id))
        .acting_as(&admin)
        .json(json!({ "role": "admin" }))
        .await
        .assert_redirect_to("/settings/team");
    assert_eq!(User::find_or_fail(viewer.id).await?.role, Role::Admin);

    app.put(format!("/settings/team/{}", admin.id))
        .acting_as(&admin)
        .json(json!({ "role": "viewer" }))
        .await
        .assert_redirect_to("/settings/team");
    assert_eq!(User::find_or_fail(admin.id).await?.role, Role::Viewer);

    Ok(())
}

#[laravel::test]
async fn people_can_be_removed_except_yourself_and_the_last_admin(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let viewer = User::factory().viewer().create().await?;

    app.delete(format!("/settings/team/{}", admin.id))
        .acting_as(&admin)
        .await
        .assert_unprocessable();
    app.assert_database_count("users", 2).await;

    app.delete(format!("/settings/team/{}", viewer.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/settings/team");
    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn an_invitation_is_emailed_with_its_join_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = create!(User::factory() { name: "Abigail" }).await?;

    let response = app
        .post("/settings/invitations")
        .acting_as(&admin)
        .json(json!({ "email": "new@example.com", "role": "viewer" }))
        .follow_redirects()
        .await;

    mail.assert_queued_times::<TeamInvitation>(1);
    let queued = mail.queued::<TeamInvitation>();
    let invitation = &queued[0];
    let url = invitation.mailable().url.clone();

    assert!(invitation.has_to("new@example.com"));
    assert_eq!(invitation.mailable().inviter, "Abigail");
    assert!(url.starts_with("http") && url.contains("/join/"));
    assert!(
        invitation
            .text()
            .is_some_and(|text| text.contains(&url) && text.contains("a viewer"))
    );
    assert!(
        invitation
            .html()
            .is_some_and(|html| html.contains(&url) && html.contains("Abigail") && html.contains("a viewer"))
    );
    response.assert_inertia().flash("invitation.url", url.as_str());

    app.get(join_path(&url))
        .await
        .assert_inertia()
        .component("auth/AcceptInvitation");

    Ok(())
}

#[laravel::test]
async fn the_invitation_email_escapes_the_inviters_name(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = create!(User::factory() { name: "<img src=x onerror=alert(1)>" }).await?;

    app.post("/settings/invitations")
        .acting_as(&admin)
        .json(json!({ "email": "new@example.com", "role": "admin" }))
        .await
        .assert_redirect();

    mail.assert_queued_where::<TeamInvitation>(|queued| {
        queued.html().is_some_and(|html| {
            !html.contains("<img") && html.contains("&lt;img src=x onerror=alert(1)&gt;") && html.contains("an admin")
        })
    });

    Ok(())
}

#[laravel::test]
async fn resending_an_invitation_emails_a_fresh_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().create().await?;
    let viewer = User::factory().viewer().create().await?;
    let invitation = create!(Invitation {
        email: "new@example.com",
        role: Role::Admin,
        token_hash: Invitation::hash("first-token"),
        expires_at: laravel::now().plus(1.hour()),
    })
    .await?;
    let resend = format!("/settings/invitations/{}/resend", invitation.id);

    app.post(&resend).acting_as(&viewer).await.assert_forbidden();
    mail.assert_nothing_sent();

    app.post(&resend)
        .acting_as(&admin)
        .await
        .assert_redirect_to("/settings/team");

    mail.assert_queued_where::<TeamInvitation>(|queued| {
        queued.has_to("new@example.com") && queued.mailable().role == Role::Admin
    });
    let url = mail.queued::<TeamInvitation>()[0].mailable().url.clone();

    let refreshed = Invitation::find_or_fail(invitation.id).await?;
    assert!(refreshed.expires_at > laravel::now().plus(6.days()).timestamp());
    app.get("/join/first-token").await.assert_not_found();
    app.get(join_path(&url))
        .await
        .assert_inertia()
        .component("auth/AcceptInvitation")
        .equals("email", "new@example.com");

    Ok(())
}

fn join_path(url: &str) -> String {
    format!("/join/{}", url.rsplit("/join/").next().unwrap())
}
