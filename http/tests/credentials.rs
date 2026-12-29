//! HC01: a request without a registered client's token gets nothing (SC-003, FR-014 to FR-016).

#![cfg(unix)]

mod harness;

use harness::{Request, Response, World, search};

fn refused(response: &Response, what: &str) {
    assert_eq!(response.status, 401, "{what}");
    assert_eq!(
        response.header("www-authenticate"),
        Some("Bearer"),
        "{what}"
    );
    assert!(response.body.is_empty(), "{what}");
}

#[test]
fn hc01_no_unknown_malformed_or_revoked_token_is_served() {
    let mut world = World::start();
    let token = world.token.clone();
    let digits = token
        .strip_prefix("sammy1-")
        .expect("the prefix")
        .to_owned();
    let unknown = format!("sammy1-{}", "0".repeat(64));
    let revoked = world.owner.add("gone");
    assert_eq!(
        world.owner.tell("client revoke gone")["ok"],
        "client_revoked"
    );
    let good = world.post(&search());
    let bearer = |value: &str| good.clone().set("Authorization", value);

    for (what, request) in [
        ("none", good.clone().without("Authorization")),
        ("unknown", bearer(&format!("Bearer {unknown}"))),
        ("revoked", bearer(&format!("Bearer {revoked}"))),
        ("no scheme", bearer(&token)),
        ("another scheme", bearer(&format!("Basic {token}"))),
        ("a lower-case scheme", bearer(&format!("bearer {token}"))),
        ("two spaces", bearer(&format!("Bearer  {token}"))),
        ("more behind", bearer(&format!("Bearer {token} x"))),
        (
            "short",
            bearer(&format!("Bearer {}", &token[..token.len() - 1])),
        ),
        ("long", bearer(&format!("Bearer {token}0"))),
        (
            "upper case",
            bearer(&format!("Bearer sammy1-{}", digits.to_uppercase())),
        ),
        ("another prefix", bearer(&format!("Bearer sammy2-{digits}"))),
        (
            "twice",
            good.clone()
                .add("Authorization", &format!("Bearer {token}")),
        ),
        (
            "a wrong one first",
            bearer(&format!("Bearer {unknown}")).add("Authorization", &format!("Bearer {token}")),
        ),
        (
            "another header",
            good.clone()
                .without("Authorization")
                .add("X-Api-Key", &token),
        ),
    ] {
        refused(&request.send(), what);
    }

    // In the query or the path it is never read.
    for target in [format!("/mcp?token={token}"), format!("/mcp/{token}")] {
        let mut request = good.clone().without("Authorization");
        request.target = target;
        let response = request.send();
        assert_eq!(response.status, 404);
        assert!(response.body.is_empty());
    }
    // Nor in the body, where it is only ever read as MCP.
    let body = String::from_utf8(search()).expect("text").replacen(
        '{',
        &format!(r#"{{"authorization":"Bearer {token}","#),
        1,
    );
    refused(
        &Request::post(world.http.address, &token, body.as_bytes())
            .without("Authorization")
            .send(),
        "in the body",
    );

    assert_eq!(good.send().status, 200);
    world.http.stop();
    // Only the last one reached the provider.
    assert_eq!(world.service.stop().0, 1);
}

/// The service answers an unknown token before it has read the body and closes. A body too long
/// for the channel to hold then cannot be written whole, and the caller is still told why.
#[test]
fn hc01_an_unknown_token_with_a_long_body_is_told_so() {
    let world = World::start();
    let mut body = search();
    body.resize(sammy::mcp::MAX_LINE_BYTES, b' ');
    let unknown = format!("sammy1-{}", "0".repeat(64));
    for _ in 0..20 {
        refused(
            &Request::post(world.http.address, &unknown, &body).send(),
            "a long body",
        );
    }
    let counted = world.http.stop().counts;
    assert_eq!((counted["credential"], counted["unavailable"]), (20, 0));
    assert_eq!(world.service.stop().0, 0);
}
