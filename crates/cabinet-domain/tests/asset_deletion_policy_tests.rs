use cabinet_domain::asset::CurrentAssetReferenceCounts;

#[test]
fn original_deletion_requires_zero_current_document_and_canvas_references() {
    assert!(
        CurrentAssetReferenceCounts::new(0, 0).allows_original_deletion(),
        "an asset with no current references is eligible"
    );
    assert!(!CurrentAssetReferenceCounts::new(1, 0).allows_original_deletion());
    assert!(!CurrentAssetReferenceCounts::new(0, 1).allows_original_deletion());
    assert!(!CurrentAssetReferenceCounts::new(1, 1).allows_original_deletion());
}
