use std::fs;

use cabinet_adapters::durable_search_projection_generation_repository::DurableSearchProjectionGenerationRepository;
use cabinet_ports::search_projection_generation::{GenerationEvent, SearchProjectionGeneration};
use cabinet_ports::search_projection_generation_repository::{
    SearchProjectionGenerationCreateOutcome, SearchProjectionGenerationRepository,
    SearchProjectionGenerationRepositoryError,
};

#[test]
fn repository_persists_generation_across_restart_and_replaces_expected_state() {
    let root = temp_root("restart");
    let initial = SearchProjectionGeneration::absent()
        .transition(GenerationEvent::BuildRequested)
        .unwrap();
    let mut repository = DurableSearchProjectionGenerationRepository::new(root.clone());
    assert_eq!(
        repository.create(initial.clone()).unwrap(),
        SearchProjectionGenerationCreateOutcome::Created
    );
    let replacement = initial
        .clone()
        .transition(GenerationEvent::BuildSucceeded)
        .unwrap();
    repository.replace(replacement.clone(), initial).unwrap();
    assert_eq!(
        DurableSearchProjectionGenerationRepository::new(root.clone())
            .get()
            .unwrap(),
        Some(replacement)
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn repository_rejects_stale_or_corrupt_state() {
    let root = temp_root("corrupt");
    let initial = SearchProjectionGeneration::absent()
        .transition(GenerationEvent::BuildRequested)
        .unwrap();
    let mut repository = DurableSearchProjectionGenerationRepository::new(root.clone());
    repository.create(initial.clone()).unwrap();
    assert_eq!(
        repository.replace(
            SearchProjectionGeneration::absent(),
            SearchProjectionGeneration::absent()
        ),
        Err(SearchProjectionGenerationRepositoryError::Conflict)
    );
    fs::write(
        root.join("search-projection-generation/state.record"),
        "corrupt",
    )
    .unwrap();
    assert_eq!(
        DurableSearchProjectionGenerationRepository::new(root.clone()).get(),
        Err(SearchProjectionGenerationRepositoryError::CorruptedRecord)
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn repository_round_trips_every_generation_state() {
    let states = [
        SearchProjectionGeneration::Absent,
        SearchProjectionGeneration::Building {
            active: None,
            shadow: "initial-shadow".into(),
        },
        SearchProjectionGeneration::ShadowReady {
            active: Some("active-1".into()),
            shadow: "shadow-1".into(),
        },
        SearchProjectionGeneration::Validating {
            active: None,
            shadow: "shadow-1".into(),
        },
        SearchProjectionGeneration::Active("active-1".into()),
        SearchProjectionGeneration::Degraded {
            active: "active-1".into(),
        },
        SearchProjectionGeneration::Rebuilding {
            active: "active-1".into(),
            shadow: "shadow-1".into(),
        },
        SearchProjectionGeneration::RecoveryRequired {
            active: None,
            failed_shadow: "failed-shadow".into(),
        },
    ];
    for (index, state) in states.into_iter().enumerate() {
        let root = temp_root(&format!("state-{index}"));
        let mut repository = DurableSearchProjectionGenerationRepository::new(root.clone());
        repository.create(state.clone()).unwrap();
        assert_eq!(repository.get().unwrap(), Some(state));
        let _ = fs::remove_dir_all(root);
    }
}

fn temp_root(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "cabinet-search-projection-generation-{name}-{}",
        std::process::id()
    ))
}
