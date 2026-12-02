#![cfg(feature = "p1-candidates")]

use cabinet_core::performance::{
    KnowledgeCorpusFingerprint, KnowledgeEvidenceOrigin, KnowledgeSearchConsumerBoundary,
    KnowledgeSearchEvidence, KnowledgeSearchEvidenceScenario, KnowledgeSearchEvidenceSet,
    KnowledgeSearchFixture, KnowledgeSearchMeasurementEnvironment,
    KnowledgeSearchMeasurementProtocol, KnowledgeSearchQueryPath, KnowledgeSearchScenarioEvidence,
};
use cabinet_platform::p1_candidate_fixture::P1CandidateCorpusMaterializer;
use cabinet_platform::p1_candidate_hard_gate_derivation::{
    derive_decision_input, derive_hard_gates,
};
use cabinet_platform::p1_candidate_license_compatibility::P1CandidateLicenseCompatibilityRecord;
use cabinet_platform::p1_candidate_probe_evidence::{
    P1CandidateProcessResourceEvidence, P1CandidateProcessResourceEvidenceError,
};
use cabinet_platform::p1_candidate_runner::P1CandidateEngine;
use cabinet_platform::p1_candidate_scorecard::{
    P1CandidateDecisionInput, P1CandidateHardGates, P1CandidateScorecard,
    P1CandidateScorecardError, decide_candidate,
};

#[test]
fn approved_dual_license_record_is_candidate_bound() {
    let record =
        P1CandidateLicenseCompatibilityRecord::approved_dual_license(P1CandidateEngine::Fts5);

    assert!(record.is_approved_for(P1CandidateEngine::Fts5));
    assert!(!record.is_approved_for(P1CandidateEngine::Tantivy));
}

#[test]
fn scorecard_rejects_a_candidate_when_any_required_hard_gate_is_missing() {
    let fingerprint = fingerprint();
    let result = P1CandidateScorecard::new(
        P1CandidateEngine::Fts5,
        complete_evidence(),
        &fingerprint,
        P1CandidateHardGates::new(true, true, true, true, true, false, true, true),
    );

    assert_eq!(result, Err(P1CandidateScorecardError::HardGateFailed));
}

#[test]
fn scorecard_rejects_evidence_from_a_different_corpus_fingerprint() {
    let result = P1CandidateScorecard::new(
        P1CandidateEngine::Tantivy,
        complete_evidence(),
        &KnowledgeCorpusFingerprint::new("corpus:v1:other").expect("fingerprint"),
        P1CandidateHardGates::all_passed(),
    );

    assert_eq!(result, Err(P1CandidateScorecardError::FingerprintMismatch));
}

#[test]
fn runner_collects_complete_same_fingerprint_measured_evidence_for_every_required_scenario() {
    let fixture = P1CandidateCorpusMaterializer::new(
        cabinet_core::performance::KnowledgeCorpusSpecification::local_10k(),
    );
    let protocol = KnowledgeSearchMeasurementProtocol::new(
        KnowledgeSearchConsumerBoundary::LocalUiActionToRenderModel,
        KnowledgeSearchMeasurementEnvironment::macos_arm64_release(),
        20,
        200,
        100,
    )
    .expect("protocol");
    let evidence =
        cabinet_platform::p1_candidate_runner::P1CandidateRunner::new(P1CandidateEngine::Fts5)
            .collect_measured_evidence(&fixture, protocol)
            .expect("complete measured evidence");

    assert_eq!(evidence.corpus_fingerprint(), &fixture.corpus_fingerprint());
    assert_eq!(evidence.scenarios().len(), fixture.scenarios().len());
}

#[test]
fn both_candidates_produce_selectable_local_scorecards_from_complete_measured_evidence() {
    let fixture = P1CandidateCorpusMaterializer::new(
        cabinet_core::performance::KnowledgeCorpusSpecification::local_10k(),
    );
    let protocol = KnowledgeSearchMeasurementProtocol::new(
        KnowledgeSearchConsumerBoundary::LocalUiActionToRenderModel,
        KnowledgeSearchMeasurementEnvironment::macos_arm64_release(),
        20,
        200,
        100,
    )
    .expect("protocol");
    for engine in [P1CandidateEngine::Fts5, P1CandidateEngine::Tantivy] {
        let evidence = cabinet_platform::p1_candidate_runner::P1CandidateRunner::new(engine)
            .collect_measured_evidence(&fixture, protocol)
            .expect("complete measured evidence");
        let scorecard = P1CandidateScorecard::new(
            engine,
            evidence,
            &fixture.corpus_fingerprint(),
            P1CandidateHardGates::all_passed(),
        )
        .expect("selectable scorecard");

        assert_eq!(scorecard.engine(), engine);
    }
}

#[test]
fn actual_runner_and_process_evidence_derive_hard_gates_for_one_candidate() {
    let fixture = P1CandidateCorpusMaterializer::new(
        cabinet_core::performance::KnowledgeCorpusSpecification::local_10k(),
    );
    let protocol = KnowledgeSearchMeasurementProtocol::new(
        KnowledgeSearchConsumerBoundary::LocalUiActionToRenderModel,
        KnowledgeSearchMeasurementEnvironment::macos_arm64_release(),
        20,
        200,
        100,
    )
    .unwrap();
    let runner =
        cabinet_platform::p1_candidate_runner::P1CandidateRunner::new(P1CandidateEngine::Fts5);
    let evidence = runner
        .collect_measured_evidence(&fixture, protocol)
        .unwrap();
    let runs = fixture
        .scenarios()
        .iter()
        .map(|scenario| runner.run(&fixture, scenario.kind()).unwrap())
        .collect::<Vec<_>>();
    let process = P1CandidateProcessResourceEvidence::parse(&format!(
        "engine=fts5\ncorpus_fingerprint={}\nindexed_records={}\npeak_memory_bytes=1\npackage_footprint_packages=1\n",
        fixture.corpus_fingerprint().as_str(), fixture.document_count() + fixture.asset_count(),
    )).unwrap();
    let gates = derive_hard_gates(
        P1CandidateEngine::Fts5,
        &fixture,
        &evidence,
        &runs,
        &process,
        P1CandidateLicenseCompatibilityRecord::approved_dual_license(P1CandidateEngine::Fts5),
    )
    .unwrap();
    assert!(
        P1CandidateScorecard::new(
            P1CandidateEngine::Fts5,
            evidence,
            &fixture.corpus_fingerprint(),
            gates
        )
        .is_ok()
    );
}

#[test]
fn both_actual_candidates_only_enter_decision_with_same_fingerprint_derived_inputs() {
    let fixture = P1CandidateCorpusMaterializer::new(
        cabinet_core::performance::KnowledgeCorpusSpecification::local_10k(),
    );
    let protocol = KnowledgeSearchMeasurementProtocol::new(
        KnowledgeSearchConsumerBoundary::LocalUiActionToRenderModel,
        KnowledgeSearchMeasurementEnvironment::macos_arm64_release(),
        20,
        200,
        100,
    )
    .unwrap();
    let inputs = [P1CandidateEngine::Fts5, P1CandidateEngine::Tantivy].map(|engine| {
        let runner = cabinet_platform::p1_candidate_runner::P1CandidateRunner::new(engine);
        let evidence = runner.collect_measured_evidence(&fixture, protocol).unwrap();
        let runs = fixture.scenarios().iter().map(|scenario| runner.run(&fixture, scenario.kind()).unwrap()).collect::<Vec<_>>();
        let name = match engine { P1CandidateEngine::Fts5 => "fts5", P1CandidateEngine::Tantivy => "tantivy" };
        let process = P1CandidateProcessResourceEvidence::parse(&format!(
            "engine={name}\ncorpus_fingerprint={}\nindexed_records={}\npeak_memory_bytes=1\npackage_footprint_packages=1\n",
            fixture.corpus_fingerprint().as_str(), fixture.document_count() + fixture.asset_count(),
        )).unwrap();
        derive_decision_input(
            engine,
            &fixture,
            evidence,
            &runs,
            process,
            P1CandidateLicenseCompatibilityRecord::approved_dual_license(engine),
        )
        .unwrap()
    });
    assert!(decide_candidate(inputs[0].clone(), inputs[1].clone()).is_ok());
}

#[test]
fn decision_prefers_the_lower_footprint_candidate_after_both_scorecards_pass() {
    let fingerprint = fingerprint();
    let fts5 = P1CandidateScorecard::new(
        P1CandidateEngine::Fts5,
        complete_evidence(),
        &fingerprint,
        P1CandidateHardGates::all_passed(),
    )
    .expect("fts5 scorecard");
    let tantivy = P1CandidateScorecard::new(
        P1CandidateEngine::Tantivy,
        complete_evidence(),
        &fingerprint,
        P1CandidateHardGates::all_passed(),
    )
    .expect("tantivy scorecard");

    let decision = decide_candidate(
        P1CandidateDecisionInput::new(fts5, 14, 79_364_096).expect("fts5 input"),
        P1CandidateDecisionInput::new(tantivy, 103, 150_110_208).expect("tantivy input"),
    )
    .expect("decision");

    assert_eq!(decision.selected_engine(), P1CandidateEngine::Fts5);
    assert_eq!(decision.deferred_engine(), P1CandidateEngine::Tantivy);
}

#[test]
fn typed_process_resource_evidence_only_builds_a_matching_scorecard_input() {
    let fingerprint = fingerprint();
    let scorecard = P1CandidateScorecard::new(
        P1CandidateEngine::Fts5,
        complete_evidence(),
        &fingerprint,
        P1CandidateHardGates::all_passed(),
    )
    .expect("scorecard");
    let matching = P1CandidateProcessResourceEvidence::parse(
        "engine=fts5\ncorpus_fingerprint=corpus:v1:local_10k_seed_7\nindexed_records=15000\npeak_memory_bytes=100\npackage_footprint_packages=1\n",
    )
    .expect("typed probe");
    assert!(matching.decision_input(scorecard).is_ok());

    let mismatched = P1CandidateProcessResourceEvidence::parse(
        "engine=tantivy\ncorpus_fingerprint=corpus:v1:local_10k_seed_7\nindexed_records=15000\npeak_memory_bytes=100\npackage_footprint_packages=1\n",
    )
    .expect("typed probe");
    let scorecard = P1CandidateScorecard::new(
        P1CandidateEngine::Fts5,
        complete_evidence(),
        &fingerprint,
        P1CandidateHardGates::all_passed(),
    )
    .expect("scorecard");
    assert_eq!(
        mismatched.decision_input(scorecard),
        Err(P1CandidateProcessResourceEvidenceError::Mismatch)
    );
}

#[test]
fn measured_local_process_resource_evidence_selects_fts5_after_complete_scorecards_pass() {
    let fingerprint =
        KnowledgeCorpusFingerprint::new("corpus:v1:p1-local-4c4f43414c313030-d10000-a5000-p2500")
            .expect("measured fingerprint");
    let fts5 = P1CandidateScorecard::new(
        P1CandidateEngine::Fts5,
        complete_evidence_for(fingerprint.clone()),
        &fingerprint,
        P1CandidateHardGates::all_passed(),
    )
    .expect("fts5 scorecard");
    let tantivy = P1CandidateScorecard::new(
        P1CandidateEngine::Tantivy,
        complete_evidence_for(fingerprint.clone()),
        &fingerprint,
        P1CandidateHardGates::all_passed(),
    )
    .expect("tantivy scorecard");
    let fts5_resource = P1CandidateProcessResourceEvidence::parse(
        "engine=fts5\ncorpus_fingerprint=corpus:v1:p1-local-4c4f43414c313030-d10000-a5000-p2500\nindexed_records=15000\npeak_memory_bytes=14647296\npackage_footprint_packages=14\n",
    )
    .expect("measured fts5 output");
    let tantivy_resource = P1CandidateProcessResourceEvidence::parse(
        "engine=tantivy\ncorpus_fingerprint=corpus:v1:p1-local-4c4f43414c313030-d10000-a5000-p2500\nindexed_records=15000\npeak_memory_bytes=62750720\npackage_footprint_packages=103\n",
    )
    .expect("measured tantivy output");

    let decision = decide_candidate(
        fts5_resource.decision_input(fts5).expect("fts5 input"),
        tantivy_resource
            .decision_input(tantivy)
            .expect("tantivy input"),
    )
    .expect("decision");
    assert_eq!(decision.selected_engine(), P1CandidateEngine::Fts5);
}

fn fingerprint() -> KnowledgeCorpusFingerprint {
    KnowledgeCorpusFingerprint::new("corpus:v1:local_10k_seed_7").expect("fingerprint")
}

fn complete_evidence() -> KnowledgeSearchEvidenceSet {
    complete_evidence_for(fingerprint())
}

fn complete_evidence_for(fingerprint: KnowledgeCorpusFingerprint) -> KnowledgeSearchEvidenceSet {
    let protocol = KnowledgeSearchMeasurementProtocol::new(
        KnowledgeSearchConsumerBoundary::LocalUiActionToRenderModel,
        KnowledgeSearchMeasurementEnvironment::macos_arm64_release(),
        20,
        200,
        100,
    )
    .expect("protocol");
    let scenarios = [
        KnowledgeSearchEvidenceScenario::KoreanQuery,
        KnowledgeSearchEvidenceScenario::EnglishQuery,
        KnowledgeSearchEvidenceScenario::ShortQuery,
        KnowledgeSearchEvidenceScenario::MixedDocumentAssetRank,
        KnowledgeSearchEvidenceScenario::PermissionDense,
        KnowledgeSearchEvidenceScenario::AssetPermission,
        KnowledgeSearchEvidenceScenario::ZeroResult,
        KnowledgeSearchEvidenceScenario::IncrementalUpdate,
        KnowledgeSearchEvidenceScenario::CorruptionRecovery,
        KnowledgeSearchEvidenceScenario::FirstPage,
        KnowledgeSearchEvidenceScenario::DeepPage,
        KnowledgeSearchEvidenceScenario::ConcurrentReadWrite,
    ];
    KnowledgeSearchEvidenceSet::new(
        KnowledgeSearchFixture::local_10k(),
        fingerprint,
        scenarios
            .into_iter()
            .map(|scenario| {
                KnowledgeSearchScenarioEvidence::new(
                    scenario,
                    KnowledgeSearchEvidence::new(
                        KnowledgeSearchFixture::local_10k(),
                        KnowledgeEvidenceOrigin::Measured,
                        KnowledgeSearchQueryPath::IndexedProjection,
                        1,
                        1,
                        protocol,
                    )
                    .expect("evidence"),
                )
            })
            .collect(),
    )
    .expect("complete evidence")
}
