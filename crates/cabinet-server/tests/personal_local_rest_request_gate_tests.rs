use cabinet_server::personal_local_rest_request_gate::{
    PersonalLocalRestRequestGate, PersonalLocalRestRequestGateError,
    PersonalLocalRestRequestHeaders,
};
use cabinet_usecases::local_listener_lifecycle::BoundLocalEndpoint;

fn endpoint() -> BoundLocalEndpoint {
    BoundLocalEndpoint::new("http://127.0.0.1:4242").expect("endpoint")
}

fn valid_headers() -> PersonalLocalRestRequestHeaders {
    PersonalLocalRestRequestHeaders::new(
        Some("127.0.0.1:4242"),
        None,
        Some(&format!("Bearer {}", "a".repeat(32))),
        128,
        64,
    )
}

#[test]
fn accepts_only_the_expected_host_without_a_browser_origin_and_returns_a_redacted_bearer() {
    let accepted = PersonalLocalRestRequestGate::default()
        .validate(&endpoint(), valid_headers())
        .expect("accepted request");

    assert_eq!(accepted.declared_body_bytes(), 64);
    assert!(format!("{accepted:?}").contains("<redacted>"));
}

#[test]
fn rejects_host_origin_and_authorization_before_any_body_parser_can_run() {
    let cases = [
        (
            PersonalLocalRestRequestHeaders::new(
                Some("localhost:4242"),
                None,
                Some(&format!("Bearer {}", "a".repeat(32))),
                128,
                64,
            ),
            PersonalLocalRestRequestGateError::HostRejected,
        ),
        (
            PersonalLocalRestRequestHeaders::new(
                Some("127.0.0.1:4242"),
                Some("https://untrusted.example"),
                Some(&format!("Bearer {}", "a".repeat(32))),
                128,
                64,
            ),
            PersonalLocalRestRequestGateError::OriginRejected,
        ),
        (
            PersonalLocalRestRequestHeaders::new(Some("127.0.0.1:4242"), None, None, 128, 64),
            PersonalLocalRestRequestGateError::AuthorizationMissing,
        ),
        (
            PersonalLocalRestRequestHeaders::new(
                Some("127.0.0.1:4242"),
                None,
                Some("Bearer short"),
                128,
                64,
            ),
            PersonalLocalRestRequestGateError::AuthorizationMalformed,
        ),
    ];

    for (headers, expected) in cases {
        assert_eq!(
            PersonalLocalRestRequestGate::default().validate(&endpoint(), headers),
            Err(expected)
        );
    }
}

#[test]
fn rejects_oversized_headers_and_bodies_before_parsing_them() {
    let header_limit = PersonalLocalRestRequestGate::MAX_HEADER_BYTES;
    let body_limit = PersonalLocalRestRequestGate::MAX_BODY_BYTES;

    assert_eq!(
        PersonalLocalRestRequestGate::default().validate(
            &endpoint(),
            PersonalLocalRestRequestHeaders::new(
                Some("127.0.0.1:4242"),
                None,
                Some(&format!("Bearer {}", "a".repeat(32))),
                header_limit + 1,
                0,
            ),
        ),
        Err(PersonalLocalRestRequestGateError::HeadersTooLarge)
    );
    assert_eq!(
        PersonalLocalRestRequestGate::default().validate(
            &endpoint(),
            PersonalLocalRestRequestHeaders::new(
                Some("127.0.0.1:4242"),
                None,
                Some(&format!("Bearer {}", "a".repeat(32))),
                128,
                body_limit + 1,
            ),
        ),
        Err(PersonalLocalRestRequestGateError::BodyTooLarge)
    );
}
