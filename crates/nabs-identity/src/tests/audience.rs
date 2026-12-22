//! One issuer, two protected resources: a token for one is never valid at the other.

use super::*;

const OTHER: &str = "https://nabs.example.test/mcp";

fn token(audience: Value) -> HeaderMap {
    let mut claims = access_claims("scoped");
    claims["aud"] = audience;
    claims["azp"] = json!("mcp-program");
    bearer(&sign(&claims, "at+jwt", TEST_KEY))
}

#[test]
fn each_resource_accepts_only_its_own_tokens() {
    let api = auth();
    let other = api.for_audience(OTHER);
    assert!(api.authenticate(&token(json!(AUDIENCE))).is_ok());
    assert!(other.authenticate(&token(json!(OTHER))).is_ok());
    assert!(other.authenticate(&token(json!([OTHER, "more"]))).is_ok());
    for (auth, audience) in [
        (&api, json!(OTHER)),
        (&other, json!(AUDIENCE)),
        (&other, json!("https://nabs.example.test/mcp2")),
        // Valid for both resources: refused where the narrower token is expected.
        (&other, json!([OTHER, AUDIENCE])),
        (&other, json!([])),
    ] {
        assert!(matches!(
            auth.authenticate(&token(audience)),
            Err(Denial::Unauthenticated)
        ));
    }
}

#[test]
fn a_session_names_the_account_and_the_client() {
    let session = auth()
        .for_audience(OTHER)
        .session(&token(json!(OTHER)))
        .unwrap();
    assert_eq!(session.subject, "scoped");
    assert_eq!(session.client.as_deref(), Some("mcp-program"));
    assert_eq!(session.principal.actor_id(), Uuid::from_u128(43));
}
