use cabinet_core::performance::{
    FixturePermissionVisibility, KnowledgeCorpusFingerprint, KnowledgeCorpusSpecification,
    KnowledgeSearchEvidenceScenario,
};

/// Candidate-visible source types used only by the deterministic benchmark fixture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CandidateFixtureSourceKind {
    Document,
    AssetMetadata,
}

/// Synthetic current knowledge record. It contains no user content, path or storage identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct P1CandidateFixtureRecord {
    ordinal: usize,
    source_kind: CandidateFixtureSourceKind,
    visibility: FixturePermissionVisibility,
    title: String,
    body: String,
    tags: Vec<String>,
    media_type: Option<&'static str>,
}

impl P1CandidateFixtureRecord {
    pub const fn ordinal(&self) -> usize {
        self.ordinal
    }

    pub const fn source_kind(&self) -> CandidateFixtureSourceKind {
        self.source_kind
    }

    pub const fn visibility(&self) -> FixturePermissionVisibility {
        self.visibility
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn body(&self) -> &str {
        &self.body
    }

    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    pub const fn media_type(&self) -> Option<&'static str> {
        self.media_type
    }
}

/// Gold query category for one candidate comparison scenario; never emit its query as a product log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P1CandidateFixtureScenario {
    kind: KnowledgeSearchEvidenceScenario,
    query: &'static str,
    expected_source_kinds: &'static [CandidateFixtureSourceKind],
    requires_permission_filter: bool,
    requires_deep_page: bool,
    requires_concurrent_read_write: bool,
}

impl P1CandidateFixtureScenario {
    pub const fn kind(self) -> KnowledgeSearchEvidenceScenario {
        self.kind
    }

    pub const fn query(self) -> &'static str {
        self.query
    }

    pub const fn expected_source_kinds(self) -> &'static [CandidateFixtureSourceKind] {
        self.expected_source_kinds
    }

    pub const fn requires_permission_filter(self) -> bool {
        self.requires_permission_filter
    }

    pub const fn requires_deep_page(self) -> bool {
        self.requires_deep_page
    }

    pub const fn requires_concurrent_read_write(self) -> bool {
        self.requires_concurrent_read_write
    }
}

/// Platform fixture adapter that turns the core descriptor distribution into synthetic candidate input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P1CandidateCorpusMaterializer {
    specification: KnowledgeCorpusSpecification,
}

impl P1CandidateCorpusMaterializer {
    pub const fn new(specification: KnowledgeCorpusSpecification) -> Self {
        Self { specification }
    }

    pub const fn specification(&self) -> KnowledgeCorpusSpecification {
        self.specification
    }

    pub const fn document_count(&self) -> usize {
        self.specification.document_count()
    }

    pub const fn asset_count(&self) -> usize {
        self.specification.asset_count()
    }

    /// Opaque deterministic identity of this synthetic corpus distribution.
    pub fn corpus_fingerprint(&self) -> KnowledgeCorpusFingerprint {
        let scope = if self.specification.is_current_release_scope() {
            "local"
        } else {
            "shared"
        };
        let value = format!(
            "corpus:v1:p1-{scope}-{:016x}-d{}-a{}-p{}",
            self.specification.seed(),
            self.specification.document_count(),
            self.specification.asset_count(),
            self.specification.permission_filtered_document_count(),
        );
        KnowledgeCorpusFingerprint::new(&value).expect("fixed synthetic corpus fingerprint")
    }

    pub fn document_at(&self, ordinal: usize) -> Option<P1CandidateFixtureRecord> {
        let descriptor = self.specification.descriptor_at(ordinal).ok()?;
        let (title, body, tag) = match descriptor.language() {
            cabinet_core::performance::KnowledgeCorpusLanguage::Korean => (
                format!("검색 계획 {ordinal:05}"),
                format!("한글 검색 성능 handoff rebuild zz 문서 {ordinal:05}"),
                "search/performance",
            ),
            cabinet_core::performance::KnowledgeCorpusLanguage::English => (
                format!("Search plan {ordinal:05}"),
                format!("English search performance handoff rebuild zz document {ordinal:05}"),
                "search/performance",
            ),
            cabinet_core::performance::KnowledgeCorpusLanguage::Mixed => (
                format!("Unicode café 검색 plan {ordinal:05}"),
                format!("Unicode café search handoff rebuild zz 문서 {ordinal:05}"),
                "search/unicode",
            ),
        };
        Some(P1CandidateFixtureRecord {
            ordinal,
            source_kind: CandidateFixtureSourceKind::Document,
            visibility: descriptor.permission_visibility(),
            title,
            body,
            tags: vec![tag.to_string()],
            media_type: None,
        })
    }

    pub fn asset_at(&self, ordinal: usize) -> Option<P1CandidateFixtureRecord> {
        let descriptor = self.specification.descriptor_at(ordinal).ok()?;
        descriptor
            .has_assigned_asset()
            .then(|| P1CandidateFixtureRecord {
                ordinal,
                source_kind: CandidateFixtureSourceKind::AssetMetadata,
                visibility: descriptor.permission_visibility(),
                title: format!("zz-search-handoff-{ordinal:05}.pdf"),
                body: String::new(),
                tags: Vec::new(),
                media_type: Some("application/pdf"),
            })
    }

    pub fn scenarios(&self) -> &'static [P1CandidateFixtureScenario] {
        &SCENARIOS
    }

    /// Returns the gold source kinds for this corpus size without exposing generated content.
    pub fn expected_source_kinds(
        &self,
        scenario: P1CandidateFixtureScenario,
    ) -> &'static [CandidateFixtureSourceKind] {
        if self.specification.asset_count()
            <= self.specification.permission_filtered_document_count()
        {
            match scenario.kind() {
                KnowledgeSearchEvidenceScenario::AssetPermission => NO_RESULTS,
                KnowledgeSearchEvidenceScenario::ShortQuery
                | KnowledgeSearchEvidenceScenario::MixedDocumentAssetRank => DOCUMENT_ONLY,
                _ => scenario.expected_source_kinds(),
            }
        } else {
            scenario.expected_source_kinds()
        }
    }
}

const DOCUMENT_ONLY: &[CandidateFixtureSourceKind] = &[CandidateFixtureSourceKind::Document];
const ASSET_ONLY: &[CandidateFixtureSourceKind] = &[CandidateFixtureSourceKind::AssetMetadata];
const NO_RESULTS: &[CandidateFixtureSourceKind] = &[];
const DOCUMENT_THEN_ASSET: &[CandidateFixtureSourceKind] = &[
    CandidateFixtureSourceKind::Document,
    CandidateFixtureSourceKind::AssetMetadata,
];

const SCENARIOS: [P1CandidateFixtureScenario; 12] = [
    scenario(
        KnowledgeSearchEvidenceScenario::KoreanQuery,
        "검색",
        DOCUMENT_ONLY,
    ),
    scenario(
        KnowledgeSearchEvidenceScenario::EnglishQuery,
        "English",
        DOCUMENT_ONLY,
    ),
    scenario(
        KnowledgeSearchEvidenceScenario::ShortQuery,
        "zz",
        DOCUMENT_THEN_ASSET,
    ),
    scenario(
        KnowledgeSearchEvidenceScenario::MixedDocumentAssetRank,
        "handoff",
        DOCUMENT_THEN_ASSET,
    ),
    filtered_scenario(
        KnowledgeSearchEvidenceScenario::PermissionDense,
        "English",
        DOCUMENT_ONLY,
    ),
    filtered_scenario(
        KnowledgeSearchEvidenceScenario::AssetPermission,
        "pdf",
        ASSET_ONLY,
    ),
    scenario(
        KnowledgeSearchEvidenceScenario::ZeroResult,
        "absent",
        NO_RESULTS,
    ),
    scenario(
        KnowledgeSearchEvidenceScenario::IncrementalUpdate,
        "English",
        DOCUMENT_ONLY,
    ),
    scenario(
        KnowledgeSearchEvidenceScenario::CorruptionRecovery,
        "rebuild",
        DOCUMENT_ONLY,
    ),
    scenario(
        KnowledgeSearchEvidenceScenario::FirstPage,
        "English",
        DOCUMENT_ONLY,
    ),
    deep_page_scenario(),
    concurrent_scenario(),
];

const fn scenario(
    kind: KnowledgeSearchEvidenceScenario,
    query: &'static str,
    expected_source_kinds: &'static [CandidateFixtureSourceKind],
) -> P1CandidateFixtureScenario {
    P1CandidateFixtureScenario {
        kind,
        query,
        expected_source_kinds,
        requires_permission_filter: false,
        requires_deep_page: false,
        requires_concurrent_read_write: false,
    }
}

const fn filtered_scenario(
    kind: KnowledgeSearchEvidenceScenario,
    query: &'static str,
    expected_source_kinds: &'static [CandidateFixtureSourceKind],
) -> P1CandidateFixtureScenario {
    P1CandidateFixtureScenario {
        requires_permission_filter: true,
        ..scenario(kind, query, expected_source_kinds)
    }
}

const fn deep_page_scenario() -> P1CandidateFixtureScenario {
    P1CandidateFixtureScenario {
        requires_deep_page: true,
        ..scenario(
            KnowledgeSearchEvidenceScenario::DeepPage,
            "English",
            DOCUMENT_ONLY,
        )
    }
}

const fn concurrent_scenario() -> P1CandidateFixtureScenario {
    P1CandidateFixtureScenario {
        requires_concurrent_read_write: true,
        ..scenario(
            KnowledgeSearchEvidenceScenario::ConcurrentReadWrite,
            "English",
            DOCUMENT_ONLY,
        )
    }
}
