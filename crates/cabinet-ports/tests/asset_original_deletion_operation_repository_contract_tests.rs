use cabinet_ports::asset_original_deletion_operation_repository::{
    AssetOriginalDeletionOperationRepositoryError as Error,
    AssetOriginalDeletionReservationOutcome as Outcome,
};

#[test]
fn reservation_repository_errors_are_stable_and_never_imply_absence() {
    let cases = [
        (
            Error::InvalidLimit,
            "asset_original_deletion_repository.invalid_limit",
        ),
        (
            Error::LimitExceeded,
            "asset_original_deletion_repository.limit_exceeded",
        ),
        (
            Error::NotFound,
            "asset_original_deletion_repository.not_found",
        ),
        (
            Error::Conflict,
            "asset_original_deletion_repository.conflict",
        ),
        (
            Error::AssetReserved,
            "asset_original_deletion_repository.asset_reserved",
        ),
        (
            Error::StorageUnavailable,
            "asset_original_deletion_repository.storage_unavailable",
        ),
        (
            Error::CorruptedRecord,
            "asset_original_deletion_repository.corrupted",
        ),
        (
            Error::UnsupportedSchema,
            "asset_original_deletion_repository.unsupported_schema",
        ),
    ];

    for (error, expected_code) in cases {
        assert_eq!(error.code(), expected_code);
    }
}

#[test]
fn reservation_outcomes_distinguish_new_claim_from_same_operation_replay() {
    assert_ne!(Outcome::Reserved, Outcome::AlreadyReserved);
}
