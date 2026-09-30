use std::fs;

#[test]
fn inbox_page_reader_prefers_durable_index_before_legacy_fallback() {
    let source = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/local_capture_note_store.rs"
    ))
    .expect("store source");
    let reader = source
        .split("impl CaptureInboxMetadataPageReader for LocalCaptureNoteStore")
        .nth(1)
        .and_then(|rest| rest.split("impl CaptureNoteJournalPort").next())
        .expect("reader implementation");
    let index_position = reader
        .find("load_or_rebuild_inbox_index")
        .expect("index read");
    assert!(
        index_position > 0,
        "page reader must load the durable index"
    );
    assert!(
        !reader.contains("fs::read_dir"),
        "page reader must not scan the metadata directory"
    );
}
