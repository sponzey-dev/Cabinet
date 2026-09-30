use cabinet_core::performance::{
    KnowledgeCorpusSpecification, KnowledgeFixtureDescriptor, KnowledgeFixtureDescriptorError,
    KnowledgeSearchFixture,
};

/// Platform-level classification for P0 benchmark execution. It never expands release scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum P0FixtureBenchmarkEligibility {
    CurrentLocalCandidate,
    DeferredSharedEvidence,
}

/// Adapter seam from a pure P0 corpus specification to an existing local fixture materializer.
/// Actual titles, bodies, paths and durable writes remain in the platform benchmark adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P0FixtureMaterializer {
    specification: KnowledgeCorpusSpecification,
}

impl P0FixtureMaterializer {
    pub const fn current_local() -> Self {
        Self::from_specification(KnowledgeCorpusSpecification::local_10k())
    }

    pub const fn from_specification(specification: KnowledgeCorpusSpecification) -> Self {
        Self { specification }
    }

    pub const fn document_count(self) -> usize {
        self.specification.document_count()
    }

    pub const fn asset_count(self) -> usize {
        self.specification.asset_count()
    }

    pub const fn fixture(self) -> KnowledgeSearchFixture {
        self.specification.fixture()
    }

    pub const fn benchmark_eligibility(self) -> P0FixtureBenchmarkEligibility {
        if self.specification.is_current_release_scope() {
            P0FixtureBenchmarkEligibility::CurrentLocalCandidate
        } else {
            P0FixtureBenchmarkEligibility::DeferredSharedEvidence
        }
    }

    pub fn descriptor_at(
        self,
        ordinal: usize,
    ) -> Result<KnowledgeFixtureDescriptor, KnowledgeFixtureDescriptorError> {
        self.specification.descriptor_at(ordinal)
    }
}
