use cabinet_core::performance::{
    KnowledgeCorpusFingerprint, KnowledgeSearchEvidence, KnowledgeSearchEvidenceScenario,
    KnowledgeSearchEvidenceSet, KnowledgeSearchMeasurementProtocol, KnowledgeSearchQueryPath,
    KnowledgeSearchScenarioEvidence,
};

use crate::p0_fixture_materializer::{P0FixtureBenchmarkEligibility, P0FixtureMaterializer};

/// Typed benchmark output. The process adapter supplies metrics, never query or corpus contents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P0BenchmarkMeasurement {
    scenario: KnowledgeSearchEvidenceScenario,
    query_path: KnowledgeSearchQueryPath,
    search_p95_ms: u64,
    commit_to_search_p95_ms: u64,
    measurement_protocol: KnowledgeSearchMeasurementProtocol,
}

impl P0BenchmarkMeasurement {
    pub const fn new(
        scenario: KnowledgeSearchEvidenceScenario,
        query_path: KnowledgeSearchQueryPath,
        search_p95_ms: u64,
        commit_to_search_p95_ms: u64,
        measurement_protocol: KnowledgeSearchMeasurementProtocol,
    ) -> Self {
        Self {
            scenario,
            query_path,
            search_p95_ms,
            commit_to_search_p95_ms,
            measurement_protocol,
        }
    }
}

/// Platform mapper that supplies measured P0 evidence only for the current local fixture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P0BenchmarkEvidenceAdapter {
    materializer: P0FixtureMaterializer,
}

impl P0BenchmarkEvidenceAdapter {
    pub const fn new(materializer: P0FixtureMaterializer) -> Self {
        Self { materializer }
    }

    pub fn map_measurements(
        self,
        corpus_fingerprint: KnowledgeCorpusFingerprint,
        measurements: Vec<P0BenchmarkMeasurement>,
    ) -> Result<KnowledgeSearchEvidenceSet, P0BenchmarkEvidenceAdapterError> {
        if self.materializer.benchmark_eligibility()
            != P0FixtureBenchmarkEligibility::CurrentLocalCandidate
        {
            return Err(P0BenchmarkEvidenceAdapterError::DeferredFixture);
        }

        let scenarios = measurements
            .into_iter()
            .map(|measurement| {
                if measurement.query_path == KnowledgeSearchQueryPath::FullScan {
                    return Err(P0BenchmarkEvidenceAdapterError::UnsupportedQueryPath);
                }
                let evidence = KnowledgeSearchEvidence::new(
                    self.materializer.fixture(),
                    cabinet_core::performance::KnowledgeEvidenceOrigin::Measured,
                    measurement.query_path,
                    measurement.search_p95_ms,
                    measurement.commit_to_search_p95_ms,
                    measurement.measurement_protocol,
                )
                .map_err(|_| P0BenchmarkEvidenceAdapterError::UnsupportedQueryPath)?;
                Ok(KnowledgeSearchScenarioEvidence::new(
                    measurement.scenario,
                    evidence,
                ))
            })
            .collect::<Result<Vec<_>, _>>()?;

        KnowledgeSearchEvidenceSet::new(self.materializer.fixture(), corpus_fingerprint, scenarios)
            .map_err(|_| P0BenchmarkEvidenceAdapterError::IncompleteEvidence)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum P0BenchmarkEvidenceAdapterError {
    UnsupportedQueryPath,
    IncompleteEvidence,
    DeferredFixture,
}

impl P0BenchmarkEvidenceAdapterError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::UnsupportedQueryPath => "p0_benchmark_evidence.unsupported_query_path",
            Self::IncompleteEvidence => "p0_benchmark_evidence.incomplete_evidence",
            Self::DeferredFixture => "p0_benchmark_evidence.deferred_fixture",
        }
    }
}
