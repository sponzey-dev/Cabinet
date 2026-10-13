use std::fs;

use cabinet_adapters::durable_search_projection_generation_repository::DurableSearchProjectionGenerationRepository;
use cabinet_ports::search_projection_generation::{GenerationEvent, SearchProjectionGeneration};
use cabinet_ports::search_projection_generation_repository::{
    SearchProjectionGenerationCreateOutcome, SearchProjectionGenerationRepository,
    SearchProjectionGenerationRepositoryError,
};

#[cfg(unix)]
#[test]
fn generation_record_redirect_cannot_supply_current_state() {
    let root = temp_root("record-redirect");
    let outside = root.join("outside");
    let mut source = DurableSearchProjectionGenerationRepository::new(outside.clone());
    source.create(SearchProjectionGeneration::Active("outside-active".into())).unwrap();
    fs::create_dir_all(root.join("search-projection-generation")).unwrap();
    std::os::unix::fs::symlink(outside.join("search-projection-generation/state.record"),
        root.join("search-projection-generation/state.record")).unwrap();
    let output = DurableSearchProjectionGenerationRepository::new(root.clone()).get();
    fs::remove_dir_all(root).unwrap();
    assert_eq!(output, Err(SearchProjectionGenerationRepositoryError::CorruptedRecord));
}

#[cfg(unix)]
#[test]
fn generation_record_redirect_cannot_replace_current_state() {
    let root = temp_root("replace-redirect");
    let outside = root.join("outside");
    let state = SearchProjectionGeneration::Active("outside-active".into());
    DurableSearchProjectionGenerationRepository::new(outside.clone()).create(state.clone()).unwrap();
    let external = outside.join("search-projection-generation/state.record");
    let before = fs::read(&external).unwrap();
    fs::create_dir_all(root.join("search-projection-generation")).unwrap();
    let redirected = root.join("search-projection-generation/state.record");
    std::os::unix::fs::symlink(&external, &redirected).unwrap();
    let output = DurableSearchProjectionGenerationRepository::new(root.clone())
        .replace(SearchProjectionGeneration::Absent, state);
    let preserved = fs::read(&external).unwrap() == before
        && fs::symlink_metadata(&redirected).unwrap().file_type().is_symlink();
    fs::remove_dir_all(root).unwrap();
    assert_eq!(output, Err(SearchProjectionGenerationRepositoryError::CorruptedRecord));
    assert!(preserved);
}

#[cfg(unix)]
#[test]
fn generation_root_redirect_and_dangling_namespace_do_not_mean_absence() {
    for dangling in [false, true] {
        let root = temp_root(&format!("root-redirect-{dangling}"));
        fs::create_dir_all(&root).unwrap();
        let outside = root.join("outside");
        if !dangling { fs::create_dir(&outside).unwrap(); }
        let alias = root.join("alias");
        std::os::unix::fs::symlink(&outside, &alias).unwrap();
        let output = DurableSearchProjectionGenerationRepository::new(alias).get();
        fs::remove_dir_all(root).unwrap();
        assert_eq!(output, Err(SearchProjectionGenerationRepositoryError::CorruptedRecord));
    }
}

#[cfg(unix)]
#[test]
fn generation_parent_redirect_cannot_create_an_external_state() {
    let root = temp_root("parent-redirect");
    let outside = root.join("outside");
    fs::create_dir_all(&outside).unwrap();
    std::os::unix::fs::symlink(&outside, root.join("search-projection-generation")).unwrap();
    let output = DurableSearchProjectionGenerationRepository::new(root.clone())
        .create(SearchProjectionGeneration::Active("redirected-create".into()));
    let untouched = !outside.join("state.record").exists();
    fs::remove_dir_all(root).unwrap();
    assert_eq!(output, Err(SearchProjectionGenerationRepositoryError::CorruptedRecord));
    assert!(untouched, "redirected generation creation must not affect the external namespace");
}

#[test]
fn oversized_valid_generation_record_cannot_supply_current_state() {
    let root = temp_root("oversized-read");
    let directory = root.join("search-projection-generation");
    fs::create_dir_all(&directory).unwrap();
    let payload = format!("kind\tactive\nactive\t{}\n", "78".repeat(8192));
    let checksum = payload.as_bytes().iter().fold(0xcbf29ce484222325_u64, |hash, byte|
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3));
    fs::write(directory.join("state.record"), format!("schema\t1\nchecksum\t{checksum:016x}\n{payload}")).unwrap();
    let output = DurableSearchProjectionGenerationRepository::new(root.clone()).get();
    fs::remove_dir_all(root).unwrap();
    assert!(matches!(output, Err(SearchProjectionGenerationRepositoryError::CorruptedRecord)));
}

#[test]
fn oversized_generation_create_is_rejected_before_publishing_a_record() {
    let root = temp_root("oversized-create");
    let output = DurableSearchProjectionGenerationRepository::new(root.clone())
        .create(SearchProjectionGeneration::Active("x".repeat(8192)));
    let untouched = !root.join("search-projection-generation/state.record").exists();
    let _ = fs::remove_dir_all(root);
    assert_eq!(output, Err(SearchProjectionGenerationRepositoryError::CorruptedRecord));
    assert!(untouched);
}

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
