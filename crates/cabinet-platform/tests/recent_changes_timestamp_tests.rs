use cabinet_platform::recent_changes_timestamp::format_recent_change_timestamp;

#[test]
fn formats_epoch_milliseconds_as_deterministic_utc_rfc3339() {
    assert_eq!(
        format_recent_change_timestamp(1_723_960_000_123).as_deref(),
        Some("2024-08-18T05:46:40.123Z")
    );
    assert_eq!(format_recent_change_timestamp(0), None);
}
