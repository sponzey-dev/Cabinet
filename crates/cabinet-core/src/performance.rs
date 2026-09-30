/// Fixed P0 corpus profiles used to compare future embedded search engines without changing the
/// current personal-local release scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeSearchFixture {
    Local10k,
    Shared100k,
}

impl KnowledgeSearchFixture {
    pub const fn local_10k() -> Self {
        Self::Local10k
    }

    pub const fn shared_100k() -> Self {
        Self::Shared100k
    }

    pub const fn document_count(self) -> usize {
        match self {
            Self::Local10k => 10_000,
            Self::Shared100k => 100_000,
        }
    }

    pub const fn search_p95_budget_ms(self) -> u64 {
        match self {
            Self::Local10k => 150,
            Self::Shared100k => 300,
        }
    }

    pub const fn commit_to_search_p95_budget_ms(self) -> u64 {
        1_000
    }

    pub const fn is_current_release_scope(self) -> bool {
        matches!(self, Self::Local10k)
    }
}

/// Deterministic corpus composition for one P0 search fixture. It contains distribution metadata,
/// never generated document content or user-visible query text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnowledgeCorpusSpecification {
    fixture: KnowledgeSearchFixture,
    seed: u64,
    korean_document_count: usize,
    english_document_count: usize,
    mixed_document_count: usize,
    permission_filtered_document_count: usize,
    link_count: usize,
    asset_count: usize,
}

impl KnowledgeCorpusSpecification {
    pub const fn local_10k() -> Self {
        Self {
            fixture: KnowledgeSearchFixture::Local10k,
            seed: 0x4c4f_4341_4c31_3030,
            korean_document_count: 4_000,
            english_document_count: 4_000,
            mixed_document_count: 2_000,
            permission_filtered_document_count: 2_500,
            link_count: 75_000,
            asset_count: 5_000,
        }
    }

    pub const fn shared_100k() -> Self {
        Self {
            fixture: KnowledgeSearchFixture::Shared100k,
            seed: 0x5348_4152_4544_3130,
            korean_document_count: 40_000,
            english_document_count: 40_000,
            mixed_document_count: 20_000,
            permission_filtered_document_count: 50_000,
            link_count: 750_000,
            asset_count: 50_000,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new(
        fixture: KnowledgeSearchFixture,
        seed: u64,
        korean_document_count: usize,
        english_document_count: usize,
        mixed_document_count: usize,
        permission_filtered_document_count: usize,
        link_count: usize,
        asset_count: usize,
    ) -> Result<Self, KnowledgeCorpusSpecificationError> {
        if seed == 0 {
            return Err(KnowledgeCorpusSpecificationError::ZeroSeed);
        }
        if korean_document_count
            .saturating_add(english_document_count)
            .saturating_add(mixed_document_count)
            != fixture.document_count()
        {
            return Err(KnowledgeCorpusSpecificationError::LanguageDistributionMismatch);
        }
        if permission_filtered_document_count == 0
            || permission_filtered_document_count >= fixture.document_count()
        {
            return Err(KnowledgeCorpusSpecificationError::InvalidPermissionDensity);
        }
        if link_count < fixture.document_count() {
            return Err(KnowledgeCorpusSpecificationError::InsufficientLinkDensity);
        }
        if asset_count > fixture.document_count() {
            return Err(KnowledgeCorpusSpecificationError::InvalidAssetDensity);
        }
        Ok(Self {
            fixture,
            seed,
            korean_document_count,
            english_document_count,
            mixed_document_count,
            permission_filtered_document_count,
            link_count,
            asset_count,
        })
    }

    pub const fn fixture(self) -> KnowledgeSearchFixture {
        self.fixture
    }

    pub const fn seed(self) -> u64 {
        self.seed
    }

    pub const fn document_count(self) -> usize {
        self.fixture.document_count()
    }

    pub const fn korean_document_count(self) -> usize {
        self.korean_document_count
    }

    pub const fn english_document_count(self) -> usize {
        self.english_document_count
    }

    pub const fn mixed_document_count(self) -> usize {
        self.mixed_document_count
    }

    pub const fn permission_filtered_document_count(self) -> usize {
        self.permission_filtered_document_count
    }

    pub const fn link_count(self) -> usize {
        self.link_count
    }

    pub const fn asset_count(self) -> usize {
        self.asset_count
    }

    pub const fn is_current_release_scope(self) -> bool {
        self.fixture.is_current_release_scope()
    }

    /// Returns only deterministic generation metadata; materializers own all document content.
    pub fn descriptor_at(
        self,
        ordinal: usize,
    ) -> Result<KnowledgeFixtureDescriptor, KnowledgeFixtureDescriptorError> {
        if ordinal >= self.document_count() {
            return Err(KnowledgeFixtureDescriptorError::OrdinalOutOfRange);
        }
        let language = if ordinal < self.korean_document_count {
            KnowledgeCorpusLanguage::Korean
        } else if ordinal < self.korean_document_count + self.english_document_count {
            KnowledgeCorpusLanguage::English
        } else {
            KnowledgeCorpusLanguage::Mixed
        };
        let permission_visibility = if ordinal < self.permission_filtered_document_count {
            FixturePermissionVisibility::Filtered
        } else {
            FixturePermissionVisibility::Visible
        };
        let base_link_count = self.link_count / self.document_count();
        let remaining_links = self.link_count % self.document_count();
        let assigned_link_count = base_link_count + usize::from(ordinal < remaining_links);
        Ok(KnowledgeFixtureDescriptor {
            ordinal,
            language,
            permission_visibility,
            assigned_link_count,
            has_assigned_asset: ordinal < self.asset_count,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeCorpusSpecificationError {
    ZeroSeed,
    LanguageDistributionMismatch,
    InvalidPermissionDensity,
    InsufficientLinkDensity,
    InvalidAssetDensity,
}

impl KnowledgeCorpusSpecificationError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::ZeroSeed => "knowledge_corpus.zero_seed",
            Self::LanguageDistributionMismatch => "knowledge_corpus.language_distribution_mismatch",
            Self::InvalidPermissionDensity => "knowledge_corpus.invalid_permission_density",
            Self::InsufficientLinkDensity => "knowledge_corpus.insufficient_link_density",
            Self::InvalidAssetDensity => "knowledge_corpus.invalid_asset_density",
        }
    }
}

/// Language bucket used by fixture materializers. It carries no text content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeCorpusLanguage {
    Korean,
    English,
    Mixed,
}

/// Fixture-only visibility outcome a materializer maps to an adapter-specific authorization setup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixturePermissionVisibility {
    Visible,
    Filtered,
}

/// Content-safe deterministic metadata for one benchmark fixture record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnowledgeFixtureDescriptor {
    ordinal: usize,
    language: KnowledgeCorpusLanguage,
    permission_visibility: FixturePermissionVisibility,
    assigned_link_count: usize,
    has_assigned_asset: bool,
}

impl KnowledgeFixtureDescriptor {
    pub const fn ordinal(self) -> usize {
        self.ordinal
    }

    pub const fn language(self) -> KnowledgeCorpusLanguage {
        self.language
    }

    pub const fn permission_visibility(self) -> FixturePermissionVisibility {
        self.permission_visibility
    }

    pub const fn assigned_link_count(self) -> usize {
        self.assigned_link_count
    }

    pub const fn has_assigned_asset(self) -> bool {
        self.has_assigned_asset
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeFixtureDescriptorError {
    OrdinalOutOfRange,
}

impl KnowledgeFixtureDescriptorError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::OrdinalOutOfRange => "knowledge_corpus.ordinal_out_of_range",
        }
    }
}

/// How the evidence was obtained. Only a measured local fixture can support the current release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeEvidenceOrigin {
    Measured,
    Simulated,
    Deferred,
}

/// Query execution characteristic required by P0. Query-time body/history scans are invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeSearchQueryPath {
    IndexedProjection,
    FullScan,
}

/// The user-visible boundary covered by a candidate measurement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeSearchConsumerBoundary {
    LocalUiActionToRenderModel,
    SharedOfflineMapperToSafeResponse,
}

/// Immutable runtime facts needed to reproduce a search measurement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnowledgeSearchMeasurementEnvironment {
    operating_system: &'static str,
    architecture: &'static str,
    build_profile: &'static str,
}

impl KnowledgeSearchMeasurementEnvironment {
    pub const fn macos_arm64_release() -> Self {
        Self {
            operating_system: "macos",
            architecture: "arm64",
            build_profile: "release",
        }
    }

    pub const fn operating_system(self) -> &'static str {
        self.operating_system
    }

    pub const fn architecture(self) -> &'static str {
        self.architecture
    }

    pub const fn build_profile(self) -> &'static str {
        self.build_profile
    }
}

/// Reproducible sampling conditions for one candidate search evidence item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnowledgeSearchMeasurementProtocol {
    consumer_boundary: KnowledgeSearchConsumerBoundary,
    environment: KnowledgeSearchMeasurementEnvironment,
    warm_up_samples: usize,
    query_samples: usize,
    mutation_samples: usize,
}

impl KnowledgeSearchMeasurementProtocol {
    pub const MIN_WARM_UP_SAMPLES: usize = 20;
    pub const MIN_QUERY_SAMPLES: usize = 200;
    pub const MIN_MUTATION_SAMPLES: usize = 100;

    pub fn new(
        consumer_boundary: KnowledgeSearchConsumerBoundary,
        environment: KnowledgeSearchMeasurementEnvironment,
        warm_up_samples: usize,
        query_samples: usize,
        mutation_samples: usize,
    ) -> Result<Self, KnowledgeSearchMeasurementProtocolError> {
        if warm_up_samples < Self::MIN_WARM_UP_SAMPLES {
            return Err(KnowledgeSearchMeasurementProtocolError::InsufficientWarmUpSamples);
        }
        if query_samples < Self::MIN_QUERY_SAMPLES {
            return Err(KnowledgeSearchMeasurementProtocolError::InsufficientQuerySamples);
        }
        if mutation_samples < Self::MIN_MUTATION_SAMPLES {
            return Err(KnowledgeSearchMeasurementProtocolError::InsufficientMutationSamples);
        }
        Ok(Self {
            consumer_boundary,
            environment,
            warm_up_samples,
            query_samples,
            mutation_samples,
        })
    }

    pub const fn consumer_boundary(self) -> KnowledgeSearchConsumerBoundary {
        self.consumer_boundary
    }

    pub const fn environment(self) -> KnowledgeSearchMeasurementEnvironment {
        self.environment
    }

    pub const fn warm_up_samples(self) -> usize {
        self.warm_up_samples
    }

    pub const fn query_samples(self) -> usize {
        self.query_samples
    }

    pub const fn mutation_samples(self) -> usize {
        self.mutation_samples
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeSearchMeasurementProtocolError {
    InsufficientWarmUpSamples,
    InsufficientQuerySamples,
    InsufficientMutationSamples,
}

impl KnowledgeSearchMeasurementProtocolError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InsufficientWarmUpSamples => {
                "knowledge_search_evidence.insufficient_warm_up_samples"
            }
            Self::InsufficientQuerySamples => {
                "knowledge_search_evidence.insufficient_query_samples"
            }
            Self::InsufficientMutationSamples => {
                "knowledge_search_evidence.insufficient_mutation_samples"
            }
        }
    }
}

/// A bounded measurement summary for P1 search and commit-to-search freshness evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnowledgeSearchEvidence {
    fixture: KnowledgeSearchFixture,
    origin: KnowledgeEvidenceOrigin,
    query_path: KnowledgeSearchQueryPath,
    search_p95_ms: u64,
    commit_to_search_p95_ms: u64,
    measurement_protocol: KnowledgeSearchMeasurementProtocol,
}

impl KnowledgeSearchEvidence {
    pub fn new(
        fixture: KnowledgeSearchFixture,
        origin: KnowledgeEvidenceOrigin,
        query_path: KnowledgeSearchQueryPath,
        search_p95_ms: u64,
        commit_to_search_p95_ms: u64,
        measurement_protocol: KnowledgeSearchMeasurementProtocol,
    ) -> Result<Self, KnowledgeSearchEvidenceError> {
        if query_path == KnowledgeSearchQueryPath::FullScan {
            return Err(KnowledgeSearchEvidenceError::FullScanQueryPath);
        }
        if measurement_protocol.consumer_boundary != expected_consumer_boundary(fixture) {
            return Err(KnowledgeSearchEvidenceError::UnexpectedConsumerBoundary);
        }
        Ok(Self {
            fixture,
            origin,
            query_path,
            search_p95_ms,
            commit_to_search_p95_ms,
            measurement_protocol,
        })
    }

    pub const fn fixture(self) -> KnowledgeSearchFixture {
        self.fixture
    }

    pub const fn origin(self) -> KnowledgeEvidenceOrigin {
        self.origin
    }

    pub const fn query_path(self) -> KnowledgeSearchQueryPath {
        self.query_path
    }

    pub const fn search_p95_ms(self) -> u64 {
        self.search_p95_ms
    }

    pub const fn commit_to_search_p95_ms(self) -> u64 {
        self.commit_to_search_p95_ms
    }

    pub const fn measurement_protocol(self) -> KnowledgeSearchMeasurementProtocol {
        self.measurement_protocol
    }

    pub const fn meets_slo(self) -> bool {
        self.search_p95_ms <= self.fixture.search_p95_budget_ms()
            && self.commit_to_search_p95_ms <= self.fixture.commit_to_search_p95_budget_ms()
    }

    /// Shared, simulated and deferred results remain planning evidence even if they meet the SLO.
    pub const fn is_current_release_eligible(self) -> bool {
        self.fixture.is_current_release_scope()
            && matches!(self.origin, KnowledgeEvidenceOrigin::Measured)
            && self.meets_slo()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeSearchEvidenceError {
    FullScanQueryPath,
    UnexpectedConsumerBoundary,
}

impl KnowledgeSearchEvidenceError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::FullScanQueryPath => "knowledge_search_evidence.full_scan_query_path",
            Self::UnexpectedConsumerBoundary => {
                "knowledge_search_evidence.unexpected_consumer_boundary"
            }
        }
    }
}

const fn expected_consumer_boundary(
    fixture: KnowledgeSearchFixture,
) -> KnowledgeSearchConsumerBoundary {
    match fixture {
        KnowledgeSearchFixture::Local10k => {
            KnowledgeSearchConsumerBoundary::LocalUiActionToRenderModel
        }
        KnowledgeSearchFixture::Shared100k => {
            KnowledgeSearchConsumerBoundary::SharedOfflineMapperToSafeResponse
        }
    }
}

const MAX_KNOWLEDGE_CORPUS_FINGERPRINT_LEN: usize = 256;

/// Opaque, versioned identity of the corpus and its permission distribution used for a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeCorpusFingerprint(String);

impl KnowledgeCorpusFingerprint {
    pub fn new(value: &str) -> Result<Self, KnowledgeCorpusFingerprintError> {
        let value = value.trim();
        let Some(payload) = value.strip_prefix("corpus:v1:") else {
            return Err(KnowledgeCorpusFingerprintError::InvalidFingerprint);
        };
        if payload.is_empty()
            || payload.len() > MAX_KNOWLEDGE_CORPUS_FINGERPRINT_LEN
            || !payload.chars().all(|character| {
                character.is_ascii_alphanumeric() || character == '-' || character == '_'
            })
        {
            return Err(KnowledgeCorpusFingerprintError::InvalidFingerprint);
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeCorpusFingerprintError {
    InvalidFingerprint,
}

impl KnowledgeCorpusFingerprintError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidFingerprint => "knowledge_search_evidence.invalid_corpus_fingerprint",
        }
    }
}

/// Required P0 workload coverage; the values describe scenario class, never a user query/body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeSearchEvidenceScenario {
    KoreanQuery,
    EnglishQuery,
    ShortQuery,
    MixedDocumentAssetRank,
    PermissionDense,
    AssetPermission,
    ZeroResult,
    IncrementalUpdate,
    CorruptionRecovery,
    FirstPage,
    DeepPage,
    ConcurrentReadWrite,
}

const REQUIRED_KNOWLEDGE_SEARCH_EVIDENCE_SCENARIOS: [KnowledgeSearchEvidenceScenario; 12] = [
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

/// One scenario's measurement summary without query text, corpus content or logs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnowledgeSearchScenarioEvidence {
    scenario: KnowledgeSearchEvidenceScenario,
    evidence: KnowledgeSearchEvidence,
}

impl KnowledgeSearchScenarioEvidence {
    pub const fn new(
        scenario: KnowledgeSearchEvidenceScenario,
        evidence: KnowledgeSearchEvidence,
    ) -> Self {
        Self { scenario, evidence }
    }

    pub const fn scenario(self) -> KnowledgeSearchEvidenceScenario {
        self.scenario
    }

    pub const fn evidence(self) -> KnowledgeSearchEvidence {
        self.evidence
    }
}

/// Complete P0 evidence for one fixture and one immutable corpus fingerprint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeSearchEvidenceSet {
    fixture: KnowledgeSearchFixture,
    corpus_fingerprint: KnowledgeCorpusFingerprint,
    scenarios: Vec<KnowledgeSearchScenarioEvidence>,
}

impl KnowledgeSearchEvidenceSet {
    pub fn new(
        fixture: KnowledgeSearchFixture,
        corpus_fingerprint: KnowledgeCorpusFingerprint,
        scenarios: Vec<KnowledgeSearchScenarioEvidence>,
    ) -> Result<Self, KnowledgeSearchEvidenceSetError> {
        for required in REQUIRED_KNOWLEDGE_SEARCH_EVIDENCE_SCENARIOS {
            if !scenarios.iter().any(|item| item.scenario() == required) {
                return Err(KnowledgeSearchEvidenceSetError::MissingScenario(required));
            }
        }
        for (index, item) in scenarios.iter().enumerate() {
            if item.evidence().fixture() != fixture {
                return Err(KnowledgeSearchEvidenceSetError::FixtureMismatch);
            }
            if scenarios[..index]
                .iter()
                .any(|prior| prior.scenario() == item.scenario())
            {
                return Err(KnowledgeSearchEvidenceSetError::DuplicateScenario(
                    item.scenario(),
                ));
            }
        }
        Ok(Self {
            fixture,
            corpus_fingerprint,
            scenarios,
        })
    }

    pub const fn fixture(&self) -> KnowledgeSearchFixture {
        self.fixture
    }

    pub fn corpus_fingerprint(&self) -> &KnowledgeCorpusFingerprint {
        &self.corpus_fingerprint
    }

    pub fn scenarios(&self) -> &[KnowledgeSearchScenarioEvidence] {
        &self.scenarios
    }

    pub fn validate_corpus_fingerprint(
        &self,
        expected: &KnowledgeCorpusFingerprint,
    ) -> Result<(), KnowledgeSearchEvidenceSetError> {
        if &self.corpus_fingerprint != expected {
            return Err(KnowledgeSearchEvidenceSetError::FingerprintMismatch);
        }
        Ok(())
    }

    /// This is true only for complete, measured, in-budget local evidence.
    pub fn is_current_release_eligible(&self) -> bool {
        self.fixture.is_current_release_scope()
            && self
                .scenarios
                .iter()
                .all(|item| item.evidence().is_current_release_eligible())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeSearchEvidenceSetError {
    MissingScenario(KnowledgeSearchEvidenceScenario),
    DuplicateScenario(KnowledgeSearchEvidenceScenario),
    FixtureMismatch,
    FingerprintMismatch,
}

impl KnowledgeSearchEvidenceSetError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::MissingScenario(_) => "knowledge_search_evidence.missing_scenario",
            Self::DuplicateScenario(_) => "knowledge_search_evidence.duplicate_scenario",
            Self::FixtureMismatch => "knowledge_search_evidence.fixture_mismatch",
            Self::FingerprintMismatch => "knowledge_search_evidence.fingerprint_mismatch",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerformanceTarget {
    CurrentDocumentLookup,
    HistoryListLookup,
    SpecificVersionLookup,
    CurrentToVersionDiff,
    VersionToVersionDiff,
    RestorePreview,
    SearchLookup,
    PermissionAwareCurrentDocumentLookup,
    PermissionAwareSearchLookup,
    PermissionAwareGraphLookup,
    PermissionAwareAssetMetadataLookup,
    PermissionAwareAssetContentLookup,
    LinkBacklinkLookup,
    UnresolvedLinkLookup,
    OrphanDocumentLookup,
    AssetMetadataLookup,
    InboxPageLookup,
    CaptureDurableSuccess,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerformanceFixtureProfile {
    name: &'static str,
    document_count: usize,
    average_body_bytes: usize,
    link_count: usize,
    asset_count: usize,
}

impl PerformanceFixtureProfile {
    pub const fn small() -> Self {
        Self {
            name: "small",
            document_count: 50,
            average_body_bytes: 2_048,
            link_count: 150,
            asset_count: 25,
        }
    }

    pub const fn medium() -> Self {
        Self {
            name: "medium",
            document_count: 1_000,
            average_body_bytes: 4_096,
            link_count: 5_000,
            asset_count: 500,
        }
    }

    pub const fn large() -> Self {
        Self {
            name: "large",
            document_count: 10_000,
            average_body_bytes: 8_192,
            link_count: 75_000,
            asset_count: 5_000,
        }
    }

    pub const fn name(&self) -> &'static str {
        self.name
    }

    pub const fn document_count(&self) -> usize {
        self.document_count
    }

    pub const fn average_body_bytes(&self) -> usize {
        self.average_body_bytes
    }

    pub const fn link_count(&self) -> usize {
        self.link_count
    }

    pub const fn asset_count(&self) -> usize {
        self.asset_count
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeasurementEnvironment {
    name: String,
    description: String,
}

impl MeasurementEnvironment {
    pub fn new(name: &str, description: &str) -> Self {
        Self {
            name: name.trim().to_string(),
            description: description.trim().to_string(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn description(&self) -> &str {
        &self.description
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerformanceSample {
    target: PerformanceTarget,
    elapsed_ms: u64,
}

impl PerformanceSample {
    pub const fn new(target: PerformanceTarget, elapsed_ms: u64) -> Self {
        Self { target, elapsed_ms }
    }

    pub const fn target(self) -> PerformanceTarget {
        self.target
    }

    pub const fn elapsed_ms(self) -> u64 {
        self.elapsed_ms
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerformanceReport {
    fixture: PerformanceFixtureProfile,
    environment: MeasurementEnvironment,
    samples: Vec<PerformanceSample>,
}

impl PerformanceReport {
    pub fn new(
        fixture: PerformanceFixtureProfile,
        environment: MeasurementEnvironment,
        samples: Vec<PerformanceSample>,
    ) -> Self {
        Self {
            fixture,
            environment,
            samples,
        }
    }

    pub fn fixture(&self) -> &PerformanceFixtureProfile {
        &self.fixture
    }

    pub fn environment(&self) -> &MeasurementEnvironment {
        &self.environment
    }

    pub fn samples(&self) -> &[PerformanceSample] {
        &self.samples
    }

    pub fn p95_ms(&self, target: PerformanceTarget) -> Option<u64> {
        let mut elapsed: Vec<u64> = self
            .samples
            .iter()
            .filter(|sample| sample.target() == target)
            .map(|sample| sample.elapsed_ms())
            .collect();
        if elapsed.is_empty() {
            return None;
        }

        elapsed.sort_unstable();
        let nearest_rank = (elapsed.len() * 95).div_ceil(100);
        elapsed.get(nearest_rank.saturating_sub(1)).copied()
    }

    pub fn passes_ms_goal(&self, target: PerformanceTarget, goal_ms: u64) -> bool {
        self.p95_ms(target)
            .map(|elapsed_ms| elapsed_ms <= goal_ms)
            .unwrap_or(false)
    }
}
