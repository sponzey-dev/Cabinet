use cabinet_adapters::global_graph_continuation_token::{
    GlobalGraphContinuationTokenCodec, GlobalGraphContinuationTokenError,
};
use cabinet_usecases::authoritative_global_graph::{
    GlobalGraphContinuation, GlobalGraphContinuationState,
};

#[test]
fn continuation_token_round_trips_deterministically_without_plaintext_state() {
    let codec = GlobalGraphContinuationTokenCodec::new();
    let continuation = continuation();
    let first = codec.encode(&continuation).unwrap();
    let second = codec.encode(&continuation).unwrap();

    assert_eq!(first, second);
    assert!(!first.contains("workspace-1"));
    assert!(!first.contains("document-cursor-2"));
    let restored = codec.decode(&first, "workspace-1").unwrap();
    assert_eq!(restored.export_state(), continuation.export_state());
}

#[test]
fn continuation_token_rejects_tampering_and_cross_workspace_reuse() {
    let codec = GlobalGraphContinuationTokenCodec::new();
    let token = codec.encode(&continuation()).unwrap();
    let mut tampered = token.into_bytes();
    let index = tampered.len() / 2;
    tampered[index] = if tampered[index] == b'a' { b'b' } else { b'a' };
    let tampered = String::from_utf8(tampered).unwrap();

    assert_eq!(
        codec.decode(&tampered, "workspace-1"),
        Err(GlobalGraphContinuationTokenError::InvalidToken)
    );
    let valid = codec.encode(&continuation()).unwrap();
    assert_eq!(
        codec.decode(&valid, "workspace-2"),
        Err(GlobalGraphContinuationTokenError::WorkspaceMismatch)
    );
}

#[test]
fn continuation_token_rejects_oversized_input_before_decoding() {
    assert_eq!(
        GlobalGraphContinuationTokenCodec::new().decode(&"a".repeat(16_385), "workspace-1"),
        Err(GlobalGraphContinuationTokenError::InvalidToken)
    );
}

fn continuation() -> GlobalGraphContinuation {
    GlobalGraphContinuation::restore(
        GlobalGraphContinuationState::new(
            "workspace-1",
            "revision-7",
            "snapshot-7",
            Some("document-cursor-2"),
            None,
            false,
            true,
        )
        .unwrap(),
    )
    .unwrap()
}
