use app::http::handlers::keycloak_sessions::verify_token;
use openidconnect::core::{
    CoreClient, CoreIdToken, CoreIdTokenClaims, CoreJsonWebKeySet, CoreJwsSigningAlgorithm, CoreProviderMetadata,
    CoreRsaPrivateSigningKey, CoreTokenResponse,
};
use openidconnect::{AccessToken, ClientId, ClientSecret, PrivateSigningKey, RedirectUrl};
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

fn signing_key() -> CoreRsaPrivateSigningKey {
    // Public test fixture only, never an installation or identity-provider key...
    CoreRsaPrivateSigningKey::from_pem(include_str!("fixtures/oidc-test-key.pem"), None).unwrap()
}

fn client() -> app::support::keycloak::Client {
    let metadata: CoreProviderMetadata = serde_json::from_value(json!({
        "issuer": "https://identity.example.test/realms/test",
        "authorization_endpoint": "https://identity.example.test/authorize",
        "token_endpoint": "https://identity.example.test/token",
        "jwks_uri": "https://identity.example.test/keys",
        "response_types_supported": ["code"], "subject_types_supported": ["public"],
        "id_token_signing_alg_values_supported": ["RS256"]
    }))
    .unwrap();
    CoreClient::from_provider_metadata(
        metadata.set_jwks(CoreJsonWebKeySet::new(vec![signing_key().as_verification_key()])),
        ClientId::new("uppybase".into()),
        Some(ClientSecret::new("test-only".into())),
    )
    .set_redirect_uri(RedirectUrl::new("https://monitor.example.test/auth/keycloak/callback".into()).unwrap())
}

fn claims() -> Value {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    json!({"iss": "https://identity.example.test/realms/test", "sub": "subject-1", "aud": "uppybase", "azp": "uppybase", "iat": now, "exp": now + 300, "nonce": "expected-nonce"})
}

fn token(claims: Value) -> CoreTokenResponse {
    let claims: CoreIdTokenClaims = serde_json::from_value(claims).unwrap();
    let signed = CoreIdToken::new(
        claims,
        &signing_key(),
        CoreJwsSigningAlgorithm::RsaSsaPkcs1V15Sha256,
        Some(&AccessToken::new("original-access-token".into())),
        None,
    )
    .unwrap();
    serde_json::from_value(
        json!({"access_token": "original-access-token", "token_type": "Bearer", "id_token": signed.to_string()}),
    )
    .unwrap()
}

#[test]
fn accepts_a_signed_token_and_rejects_wrong_issuer_audience_authorized_party_expiry_or_nonce() {
    let client = client();
    let original = claims();
    assert_eq!(
        verify_token(&client, &token(original.clone()), "expected-nonce")
            .unwrap()
            .0,
        "subject-1"
    );
    for (field, value) in [
        ("iss", json!("https://attacker.example.test")),
        ("aud", json!("another-client")),
        ("azp", json!("another-client")),
        ("exp", json!(1)),
        ("nonce", json!("wrong-nonce")),
    ] {
        let mut changed = original.clone();
        changed[field] = value;
        assert!(
            verify_token(&client, &token(changed), "expected-nonce").is_err(),
            "accepted invalid {field}"
        );
    }
    assert!(verify_token(&client, &token(original), "another-attempt").is_err());
}

#[test]
fn rejects_a_tampered_signature_or_substituted_access_token() {
    let client = client();
    let original = serde_json::to_value(token(claims())).unwrap();
    let mut substituted = original.clone();
    substituted["access_token"] = json!("substituted");
    assert!(verify_token(&client, &serde_json::from_value(substituted).unwrap(), "expected-nonce").is_err());
    let mut tampered = original;
    let signed = tampered["id_token"].as_str().unwrap();
    let dot = signed.rfind('.').unwrap();
    let mut bytes = signed.as_bytes().to_vec();
    bytes[dot + 1] = if bytes[dot + 1] == b'A' { b'B' } else { b'A' };
    tampered["id_token"] = json!(String::from_utf8(bytes).unwrap());
    assert!(verify_token(&client, &serde_json::from_value(tampered).unwrap(), "expected-nonce").is_err());
}
