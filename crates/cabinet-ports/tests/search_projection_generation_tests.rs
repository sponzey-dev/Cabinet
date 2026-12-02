use cabinet_ports::search_projection_generation::{GenerationEvent, SearchProjectionGeneration};

#[test]
fn failed_shadow_validation_keeps_the_existing_active_generation() {
    let active = SearchProjectionGeneration::active("g1").unwrap();
    let shadow = active
        .clone()
        .transition(GenerationEvent::BuildRequested)
        .unwrap()
        .transition(GenerationEvent::BuildSucceeded)
        .unwrap()
        .transition(GenerationEvent::ValidationRequested)
        .unwrap();

    assert_eq!(
        shadow
            .transition(GenerationEvent::ValidationFailed)
            .unwrap(),
        active
    );
}

#[test]
fn successful_shadow_validation_promotes_only_the_shadow_generation() {
    let promoted = SearchProjectionGeneration::active("g1")
        .unwrap()
        .transition(GenerationEvent::BuildRequested)
        .unwrap()
        .transition(GenerationEvent::BuildSucceeded)
        .unwrap()
        .transition(GenerationEvent::ValidationRequested)
        .unwrap()
        .transition(GenerationEvent::ValidationSucceeded)
        .unwrap();

    assert_eq!(
        promoted,
        SearchProjectionGeneration::active("g1-shadow").unwrap()
    );
}

#[test]
fn initial_generation_validation_failure_requires_explicit_recovery() {
    let state = SearchProjectionGeneration::absent()
        .transition(GenerationEvent::BuildRequested)
        .unwrap()
        .transition(GenerationEvent::BuildSucceeded)
        .unwrap()
        .transition(GenerationEvent::ValidationRequested)
        .unwrap()
        .transition(GenerationEvent::ValidationFailed)
        .unwrap();

    assert!(matches!(
        state,
        SearchProjectionGeneration::RecoveryRequired { .. }
    ));
    assert!(matches!(
        state
            .transition(GenerationEvent::RecoveryRequested)
            .unwrap(),
        SearchProjectionGeneration::Building { active: None, .. }
    ));
}

#[test]
fn corrupt_active_generation_stays_degraded_until_a_verified_rebuild() {
    let state = SearchProjectionGeneration::active("g1")
        .unwrap()
        .transition(GenerationEvent::CorruptionDetected)
        .unwrap()
        .transition(GenerationEvent::RebuildRequested)
        .unwrap();
    assert!(matches!(
        state,
        SearchProjectionGeneration::Rebuilding { .. }
    ));

    let active = state
        .transition(GenerationEvent::BuildSucceeded)
        .unwrap()
        .transition(GenerationEvent::ValidationRequested)
        .unwrap()
        .transition(GenerationEvent::ValidationSucceeded)
        .unwrap();
    assert_eq!(
        active,
        SearchProjectionGeneration::active("g1-shadow").unwrap()
    );
}

#[test]
fn failed_initial_build_requires_recovery_instead_of_staying_building() {
    let failed = SearchProjectionGeneration::absent()
        .transition(GenerationEvent::BuildRequested)
        .unwrap()
        .transition(GenerationEvent::BuildFailed)
        .unwrap();
    assert!(matches!(
        failed,
        SearchProjectionGeneration::RecoveryRequired { active: None, .. }
    ));
}
