use std::{
    collections::BTreeSet,
    fs,
    path::Path,
    time::{Duration, Instant},
};

use cabinet_core::performance::{
    KnowledgeEvidenceOrigin, KnowledgeSearchEvidence, KnowledgeSearchEvidenceScenario,
    KnowledgeSearchEvidenceSet, KnowledgeSearchMeasurementProtocol, KnowledgeSearchQueryPath,
    KnowledgeSearchScenarioEvidence,
};

use crate::p1_candidate_fixture::{
    CandidateFixtureSourceKind, P1CandidateCorpusMaterializer, P1CandidateFixtureRecord,
    P1CandidateFixtureScenario,
};

/// Embedded engines compared by P1. This is a benchmark-only infrastructure choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum P1CandidateEngine {
    Fts5,
    Tantivy,
}

/// One aggregate gold-query result from a single prepared candidate index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct P1CandidateGoldOutcome {
    scenario: KnowledgeSearchEvidenceScenario,
    source_kinds: Vec<CandidateFixtureSourceKind>,
}

impl P1CandidateGoldOutcome {
    pub const fn scenario(&self) -> KnowledgeSearchEvidenceScenario {
        self.scenario
    }

    pub fn source_kinds(&self) -> &[CandidateFixtureSourceKind] {
        &self.source_kinds
    }
}

/// Public-safe aggregate from one candidate run. It intentionally excludes query text, content,
/// score, record identity and storage locator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct P1CandidateRunOutput {
    engine: P1CandidateEngine,
    scenario: KnowledgeSearchEvidenceScenario,
    visible_result_count: usize,
    source_kinds: Vec<CandidateFixtureSourceKind>,
    first_page_source_kinds: Vec<CandidateFixtureSourceKind>,
    deep_page_source_kinds: Vec<CandidateFixtureSourceKind>,
    first_page_fingerprint: u64,
    deep_page_fingerprint: u64,
    incremental_lifecycle_verified: bool,
    corruption_recovery_verified: bool,
    concurrent_lifecycle_verified: bool,
    resource_metrics: P1CandidateResourceMetrics,
}

/// Query-only latency evidence from one already-prepared in-memory candidate index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P1CandidateQueryLatencyMeasurement {
    engine: P1CandidateEngine,
    warm_up_samples: usize,
    query_samples: usize,
    query_p95: Duration,
}

/// Commit-to-search latency evidence from repeated mutation plus visible readback cycles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P1CandidateMutationLatencyMeasurement {
    engine: P1CandidateEngine,
    mutation_samples: usize,
    commit_to_search_p95: Duration,
}

impl P1CandidateMutationLatencyMeasurement {
    pub const fn engine(self) -> P1CandidateEngine {
        self.engine
    }

    pub const fn mutation_samples(self) -> usize {
        self.mutation_samples
    }

    pub const fn commit_to_search_p95(self) -> Duration {
        self.commit_to_search_p95
    }
}

impl P1CandidateQueryLatencyMeasurement {
    pub const fn engine(self) -> P1CandidateEngine {
        self.engine
    }

    pub const fn warm_up_samples(self) -> usize {
        self.warm_up_samples
    }

    pub const fn query_samples(self) -> usize {
        self.query_samples
    }

    pub const fn query_p95(self) -> Duration {
        self.query_p95
    }
}

/// Resource evidence from ephemeral disk-backed builds of one candidate index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P1CandidateResourceMetrics {
    indexed_record_count: usize,
    index_bytes: u64,
    initial_build_elapsed: Duration,
    rebuild_elapsed: Duration,
}

impl P1CandidateResourceMetrics {
    pub const fn indexed_record_count(self) -> usize {
        self.indexed_record_count
    }

    pub const fn index_bytes(self) -> u64 {
        self.index_bytes
    }

    pub const fn initial_build_elapsed(self) -> Duration {
        self.initial_build_elapsed
    }

    pub const fn rebuild_elapsed(self) -> Duration {
        self.rebuild_elapsed
    }

    pub const fn rebuild_completed(self) -> bool {
        true
    }
}

impl P1CandidateRunOutput {
    pub const fn engine(&self) -> P1CandidateEngine {
        self.engine
    }

    pub const fn scenario(&self) -> KnowledgeSearchEvidenceScenario {
        self.scenario
    }

    pub const fn visible_result_count(&self) -> usize {
        self.visible_result_count
    }

    pub fn source_kinds(&self) -> &[CandidateFixtureSourceKind] {
        &self.source_kinds
    }

    /// Bounded benchmark-only page after the engine-neutral relevance ordering is applied.
    pub fn first_page_source_kinds(&self) -> &[CandidateFixtureSourceKind] {
        &self.first_page_source_kinds
    }

    /// Bounded benchmark-only deep page after the engine-neutral relevance ordering is applied.
    pub fn deep_page_source_kinds(&self) -> &[CandidateFixtureSourceKind] {
        &self.deep_page_source_kinds
    }

    /// Opaque benchmark page digest; it never reveals a candidate identity or locator.
    pub const fn first_page_fingerprint(&self) -> u64 {
        self.first_page_fingerprint
    }

    /// Opaque benchmark page digest; it never reveals a candidate identity or locator.
    pub const fn deep_page_fingerprint(&self) -> u64 {
        self.deep_page_fingerprint
    }

    /// Candidate-only delete and reinsert readback evidence for the incremental scenario.
    pub const fn incremental_lifecycle_verified(&self) -> bool {
        self.incremental_lifecycle_verified
    }

    /// Candidate-only missing-index detection followed by a clean ephemeral rebuild.
    pub const fn corruption_recovery_verified(&self) -> bool {
        self.corruption_recovery_verified
    }

    /// Candidate-only isolated reader/writer lifecycle evidence.
    pub const fn concurrent_lifecycle_verified(&self) -> bool {
        self.concurrent_lifecycle_verified
    }

    pub const fn resource_metrics(&self) -> P1CandidateResourceMetrics {
        self.resource_metrics
    }

    /// The typed output has no content or locator field, so it cannot serialize either value.
    pub const fn contains_raw_content_or_locator(&self) -> bool {
        false
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum P1CandidateRunnerError {
    ScenarioUnavailable,
    IndexFailure,
}

/// Feature-gated infrastructure runner for one ephemeral candidate comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P1CandidateRunner {
    engine: P1CandidateEngine,
}

impl P1CandidateRunner {
    pub const fn new(engine: P1CandidateEngine) -> Self {
        Self { engine }
    }

    pub fn run(
        &self,
        fixture: &P1CandidateCorpusMaterializer,
        scenario: KnowledgeSearchEvidenceScenario,
    ) -> Result<P1CandidateRunOutput, P1CandidateRunnerError> {
        let scenario = fixture
            .scenarios()
            .iter()
            .copied()
            .find(|candidate| candidate.kind() == scenario)
            .ok_or(P1CandidateRunnerError::ScenarioUnavailable)?;
        let records = fixture_records(fixture);
        let matched_positions = match self.engine {
            P1CandidateEngine::Fts5 => run_fts5(&records, scenario)?,
            P1CandidateEngine::Tantivy => run_tantivy(&records, scenario)?,
        };
        let source_kinds = matched_positions
            .iter()
            .map(|position| {
                record_at(&records, *position).map(P1CandidateFixtureRecord::source_kind)
            })
            .collect::<Result<BTreeSet<_>, _>>()?
            .into_iter()
            .collect();
        let (first_page, deep_page) = canonical_pages(
            &records,
            &matched_positions,
            scenario.query(),
            scenario.requires_deep_page(),
        )?;
        let incremental_lifecycle_verified = if scenario.kind()
            == KnowledgeSearchEvidenceScenario::IncrementalUpdate
        {
            match self.engine {
                P1CandidateEngine::Fts5 => verify_fts5_incremental_lifecycle(&records, scenario)?,
                P1CandidateEngine::Tantivy => {
                    verify_tantivy_incremental_lifecycle(&records, scenario)?
                }
            }
        } else {
            false
        };
        let corruption_recovery_verified =
            if scenario.kind() == KnowledgeSearchEvidenceScenario::CorruptionRecovery {
                verify_corruption_recovery(self.engine, &records)?
            } else {
                false
            };
        let concurrent_lifecycle_verified =
            if scenario.kind() == KnowledgeSearchEvidenceScenario::ConcurrentReadWrite {
                verify_concurrent_lifecycle(self.engine, &records, scenario)?
            } else {
                false
            };
        let resource_metrics = measure_resources(self.engine, &records)?;
        Ok(P1CandidateRunOutput {
            engine: self.engine,
            scenario: scenario.kind(),
            visible_result_count: matched_positions.len(),
            source_kinds,
            first_page_source_kinds: first_page.source_kinds,
            deep_page_source_kinds: deep_page.source_kinds,
            first_page_fingerprint: first_page.fingerprint,
            deep_page_fingerprint: deep_page.fingerprint,
            incremental_lifecycle_verified,
            corruption_recovery_verified,
            concurrent_lifecycle_verified,
            resource_metrics,
        })
    }

    /// Measures only query execution after a single in-memory index build and required warm-up.
    pub fn measure_query_p95(
        &self,
        fixture: &P1CandidateCorpusMaterializer,
        scenario: KnowledgeSearchEvidenceScenario,
        protocol: KnowledgeSearchMeasurementProtocol,
    ) -> Result<P1CandidateQueryLatencyMeasurement, P1CandidateRunnerError> {
        let scenario = fixture
            .scenarios()
            .iter()
            .copied()
            .find(|candidate| candidate.kind() == scenario)
            .ok_or(P1CandidateRunnerError::ScenarioUnavailable)?;
        let records = fixture_records(fixture);
        let mut samples = match self.engine {
            P1CandidateEngine::Fts5 => {
                let connection = rusqlite::Connection::open_in_memory()
                    .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
                populate_fts5(&connection, &records)?;
                measure_query_samples(protocol, || {
                    query_fts5(&connection, scenario.query()).map(|_| ())
                })?
            }
            P1CandidateEngine::Tantivy => {
                let fields = tantivy_candidate_fields();
                let index = tantivy::Index::create_in_ram(fields.schema.clone());
                populate_tantivy(&index, fields.clone(), &records)?;
                let reader = index
                    .reader()
                    .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
                measure_query_samples(protocol, || {
                    query_tantivy(&index, &reader, &fields, scenario.query(), records.len())
                        .map(|_| ())
                })?
            }
        };
        Ok(P1CandidateQueryLatencyMeasurement {
            engine: self.engine,
            warm_up_samples: protocol.warm_up_samples(),
            query_samples: protocol.query_samples(),
            query_p95: p95_duration(&mut samples)?,
        })
    }

    /// Measures a write, commit and query readback cycle after the required warm-up cycles.
    pub fn measure_mutation_p95(
        &self,
        fixture: &P1CandidateCorpusMaterializer,
        scenario: KnowledgeSearchEvidenceScenario,
        protocol: KnowledgeSearchMeasurementProtocol,
    ) -> Result<P1CandidateMutationLatencyMeasurement, P1CandidateRunnerError> {
        let scenario = fixture
            .scenarios()
            .iter()
            .copied()
            .find(|candidate| candidate.kind() == scenario)
            .ok_or(P1CandidateRunnerError::ScenarioUnavailable)?;
        let records = fixture_records(fixture);
        let mut samples = match self.engine {
            P1CandidateEngine::Fts5 => measure_fts5_mutation_samples(&records, scenario, protocol)?,
            P1CandidateEngine::Tantivy => {
                measure_tantivy_mutation_samples(&records, scenario, protocol)?
            }
        };
        Ok(P1CandidateMutationLatencyMeasurement {
            engine: self.engine,
            mutation_samples: protocol.mutation_samples(),
            commit_to_search_p95: p95_duration(&mut samples)?,
        })
    }

    /// Collects complete measured evidence for the fixture's required scenario catalog.
    pub fn collect_measured_evidence(
        &self,
        fixture: &P1CandidateCorpusMaterializer,
        protocol: KnowledgeSearchMeasurementProtocol,
    ) -> Result<KnowledgeSearchEvidenceSet, P1CandidateRunnerError> {
        let mut scenarios = Vec::with_capacity(fixture.scenarios().len());
        for scenario in fixture.scenarios() {
            let query = self.measure_query_p95(fixture, scenario.kind(), protocol)?;
            let commit_to_search_p95_ms =
                if scenario.kind() == KnowledgeSearchEvidenceScenario::IncrementalUpdate {
                    duration_millis(
                        self.measure_mutation_p95(fixture, scenario.kind(), protocol)?
                            .commit_to_search_p95(),
                    )
                } else {
                    0
                };
            let evidence = KnowledgeSearchEvidence::new(
                fixture.specification().fixture(),
                KnowledgeEvidenceOrigin::Measured,
                KnowledgeSearchQueryPath::IndexedProjection,
                duration_millis(query.query_p95()),
                commit_to_search_p95_ms,
                protocol,
            )
            .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
            scenarios.push(KnowledgeSearchScenarioEvidence::new(
                scenario.kind(),
                evidence,
            ));
        }
        KnowledgeSearchEvidenceSet::new(
            fixture.specification().fixture(),
            fixture.corpus_fingerprint(),
            scenarios,
        )
        .map_err(|_| P1CandidateRunnerError::IndexFailure)
    }

    /// Executes the complete gold catalog against one prepared in-memory candidate index.
    pub fn run_gold_source_kind_outcomes(
        &self,
        fixture: &P1CandidateCorpusMaterializer,
    ) -> Result<Vec<P1CandidateGoldOutcome>, P1CandidateRunnerError> {
        let records = fixture_records(fixture);
        match self.engine {
            P1CandidateEngine::Fts5 => {
                let connection = rusqlite::Connection::open_in_memory()
                    .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
                populate_fts5(&connection, &records)?;
                fixture
                    .scenarios()
                    .iter()
                    .copied()
                    .map(|scenario| {
                        gold_outcome(
                            scenario,
                            query_fts5(&connection, scenario.query())?,
                            &records,
                        )
                    })
                    .collect()
            }
            P1CandidateEngine::Tantivy => {
                let fields = tantivy_candidate_fields();
                let index = tantivy::Index::create_in_ram(fields.schema.clone());
                populate_tantivy(&index, fields.clone(), &records)?;
                let reader = index
                    .reader()
                    .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
                fixture
                    .scenarios()
                    .iter()
                    .copied()
                    .map(|scenario| {
                        gold_outcome(
                            scenario,
                            query_tantivy(
                                &index,
                                &reader,
                                &fields,
                                scenario.query(),
                                records.len(),
                            )?,
                            &records,
                        )
                    })
                    .collect()
            }
        }
    }
}

fn measure_query_samples(
    protocol: KnowledgeSearchMeasurementProtocol,
    mut query: impl FnMut() -> Result<(), P1CandidateRunnerError>,
) -> Result<Vec<Duration>, P1CandidateRunnerError> {
    for _ in 0..protocol.warm_up_samples() {
        query()?;
    }
    let mut samples = Vec::with_capacity(protocol.query_samples());
    for _ in 0..protocol.query_samples() {
        let started = Instant::now();
        query()?;
        samples.push(started.elapsed());
    }
    Ok(samples)
}

fn measure_mutation_samples(
    protocol: KnowledgeSearchMeasurementProtocol,
    mut mutation: impl FnMut() -> Result<(), P1CandidateRunnerError>,
) -> Result<Vec<Duration>, P1CandidateRunnerError> {
    for _ in 0..protocol.warm_up_samples() {
        mutation()?;
    }
    let mut samples = Vec::with_capacity(protocol.mutation_samples());
    for _ in 0..protocol.mutation_samples() {
        let started = Instant::now();
        mutation()?;
        samples.push(started.elapsed());
    }
    Ok(samples)
}

fn p95_duration(samples: &mut [Duration]) -> Result<Duration, P1CandidateRunnerError> {
    if samples.is_empty() {
        return Err(P1CandidateRunnerError::IndexFailure);
    }
    samples.sort_unstable();
    let index = (samples.len() * 95).div_ceil(100).saturating_sub(1);
    samples
        .get(index)
        .copied()
        .ok_or(P1CandidateRunnerError::IndexFailure)
}

fn duration_millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

fn fixture_records(fixture: &P1CandidateCorpusMaterializer) -> Vec<P1CandidateFixtureRecord> {
    let mut records = Vec::with_capacity(fixture.document_count() + fixture.asset_count());
    for ordinal in 0..fixture.document_count() {
        if let Some(document) = fixture.document_at(ordinal) {
            records.push(document);
        }
        if let Some(asset) = fixture.asset_at(ordinal) {
            records.push(asset);
        }
    }
    records
}

fn record_at(
    records: &[P1CandidateFixtureRecord],
    position: usize,
) -> Result<&P1CandidateFixtureRecord, P1CandidateRunnerError> {
    records
        .get(position)
        .ok_or(P1CandidateRunnerError::IndexFailure)
}

fn gold_outcome(
    scenario: P1CandidateFixtureScenario,
    matched_positions: Vec<usize>,
    records: &[P1CandidateFixtureRecord],
) -> Result<P1CandidateGoldOutcome, P1CandidateRunnerError> {
    Ok(P1CandidateGoldOutcome {
        scenario: scenario.kind(),
        source_kinds: source_kinds_for_positions(records, &matched_positions)?,
    })
}

fn source_kinds_for_positions(
    records: &[P1CandidateFixtureRecord],
    positions: &[usize],
) -> Result<Vec<CandidateFixtureSourceKind>, P1CandidateRunnerError> {
    positions
        .iter()
        .map(|position| record_at(records, *position).map(P1CandidateFixtureRecord::source_kind))
        .collect::<Result<BTreeSet<_>, _>>()
        .map(|kinds| kinds.into_iter().collect())
}

struct P1CandidatePage {
    source_kinds: Vec<CandidateFixtureSourceKind>,
    fingerprint: u64,
}

fn canonical_pages(
    records: &[P1CandidateFixtureRecord],
    matched_positions: &[usize],
    query: &str,
    include_deep_page: bool,
) -> Result<(P1CandidatePage, P1CandidatePage), P1CandidateRunnerError> {
    const FIRST_PAGE_SIZE: usize = 20;

    let normalized_query = query.to_lowercase();
    let mut matched = matched_positions
        .iter()
        .map(|position| record_at(records, *position))
        .collect::<Result<Vec<_>, _>>()?;
    matched.sort_by_key(|record| canonical_rank_key(record, &normalized_query));
    let first_page = canonical_page(&matched, 0, FIRST_PAGE_SIZE);
    let deep_page = if include_deep_page {
        canonical_page(&matched, FIRST_PAGE_SIZE, FIRST_PAGE_SIZE)
    } else {
        P1CandidatePage {
            source_kinds: Vec::new(),
            fingerprint: 0,
        }
    };
    Ok((first_page, deep_page))
}

fn canonical_page(
    records: &[&P1CandidateFixtureRecord],
    start: usize,
    page_size: usize,
) -> P1CandidatePage {
    let page = records
        .iter()
        .skip(start)
        .take(page_size)
        .copied()
        .collect::<Vec<_>>();
    let mut fingerprint = 0xcbf2_9ce4_8422_2325_u64;
    for record in &page {
        fingerprint ^= record.ordinal() as u64;
        fingerprint = fingerprint.wrapping_mul(0x0000_0100_0000_01b3);
        fingerprint ^= record.source_kind() as u64;
        fingerprint = fingerprint.wrapping_mul(0x0000_0100_0000_01b3);
    }
    P1CandidatePage {
        source_kinds: page
            .into_iter()
            .map(P1CandidateFixtureRecord::source_kind)
            .collect(),
        fingerprint,
    }
}

fn canonical_rank_key(
    record: &P1CandidateFixtureRecord,
    normalized_query: &str,
) -> (u8, String, CandidateFixtureSourceKind, usize) {
    let primary = record.title().to_lowercase();
    let tier = if primary.contains(normalized_query) {
        0
    } else if record
        .tags()
        .iter()
        .any(|tag| tag.to_lowercase().contains(normalized_query))
    {
        1
    } else {
        2
    };
    (tier, primary, record.source_kind(), record.ordinal())
}

fn run_fts5(
    records: &[P1CandidateFixtureRecord],
    scenario: P1CandidateFixtureScenario,
) -> Result<Vec<usize>, P1CandidateRunnerError> {
    use rusqlite::Connection;

    let connection =
        Connection::open_in_memory().map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    populate_fts5(&connection, records)?;
    query_fts5(&connection, scenario.query())
}

fn query_fts5(
    connection: &rusqlite::Connection,
    query: &str,
) -> Result<Vec<usize>, P1CandidateRunnerError> {
    let mut statement = connection
        .prepare(
            "SELECT candidate_fts.rowid \
             FROM candidate_fts JOIN candidate_visibility ON candidate_fts.rowid = candidate_visibility.rowid \
             WHERE candidate_fts MATCH ?1 AND candidate_visibility.visible = 1 \
             ORDER BY candidate_fts.rowid",
        )
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    statement
        .query_map([query], |row| row.get::<_, i64>(0))
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?
        .map(|row| {
            row.map_err(|_| P1CandidateRunnerError::IndexFailure)
                .and_then(rowid_to_position)
        })
        .collect()
}

fn measure_fts5_mutation_samples(
    records: &[P1CandidateFixtureRecord],
    scenario: P1CandidateFixtureScenario,
    protocol: KnowledgeSearchMeasurementProtocol,
) -> Result<Vec<Duration>, P1CandidateRunnerError> {
    let connection =
        rusqlite::Connection::open_in_memory().map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    populate_fts5(&connection, records)?;
    let baseline = query_fts5(&connection, scenario.query())?;
    let Some(target) = baseline.first().copied() else {
        return Err(P1CandidateRunnerError::IndexFailure);
    };
    let rowid = i64::try_from(target + 1).map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    let target_record = record_at(records, target)?.clone();
    measure_mutation_samples(protocol, || {
        connection
            .execute_batch("BEGIN IMMEDIATE;")
            .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
        connection
            .execute("DELETE FROM candidate_fts WHERE rowid = ?1", [rowid])
            .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
        connection
            .execute("DELETE FROM candidate_visibility WHERE rowid = ?1", [rowid])
            .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
        insert_fts5_record(&connection, rowid, &target_record)?;
        connection
            .execute_batch("COMMIT;")
            .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
        if query_fts5(&connection, scenario.query())?.contains(&target) {
            Ok(())
        } else {
            Err(P1CandidateRunnerError::IndexFailure)
        }
    })
}

fn verify_fts5_incremental_lifecycle(
    records: &[P1CandidateFixtureRecord],
    scenario: P1CandidateFixtureScenario,
) -> Result<bool, P1CandidateRunnerError> {
    let connection =
        rusqlite::Connection::open_in_memory().map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    populate_fts5(&connection, records)?;
    let baseline = query_fts5(&connection, scenario.query())?;
    let Some(target) = baseline.first().copied() else {
        return Ok(false);
    };
    let rowid = i64::try_from(target + 1).map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    connection
        .execute("DELETE FROM candidate_fts WHERE rowid = ?1", [rowid])
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    connection
        .execute("DELETE FROM candidate_visibility WHERE rowid = ?1", [rowid])
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    let after_delete = query_fts5(&connection, scenario.query())?;
    insert_fts5_record(&connection, rowid, record_at(records, target)?)?;
    let after_reinsert = query_fts5(&connection, scenario.query())?;
    Ok(after_delete.len() + 1 == baseline.len()
        && after_reinsert.len() == baseline.len()
        && after_reinsert.contains(&target))
}

fn measure_resources(
    engine: P1CandidateEngine,
    records: &[P1CandidateFixtureRecord],
) -> Result<P1CandidateResourceMetrics, P1CandidateRunnerError> {
    let root = tempfile::tempdir().map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    let initial_path = root.path().join("initial");
    let initial_started = Instant::now();
    build_disk_index(engine, &initial_path, records)?;
    let initial_build_elapsed = initial_started.elapsed();
    let index_bytes = directory_size(&initial_path)?;

    let rebuild_path = root.path().join("rebuild");
    let rebuild_started = Instant::now();
    build_disk_index(engine, &rebuild_path, records)?;
    let rebuild_elapsed = rebuild_started.elapsed();

    Ok(P1CandidateResourceMetrics {
        indexed_record_count: records.len(),
        index_bytes,
        initial_build_elapsed,
        rebuild_elapsed,
    })
}

fn verify_corruption_recovery(
    engine: P1CandidateEngine,
    records: &[P1CandidateFixtureRecord],
) -> Result<bool, P1CandidateRunnerError> {
    let root = tempfile::tempdir().map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    let index_path = root.path().join("corruption");
    build_disk_index(engine, &index_path, records)?;

    let marker = match engine {
        P1CandidateEngine::Fts5 => index_path.join("candidate.sqlite"),
        P1CandidateEngine::Tantivy => index_path.join("meta.json"),
    };
    fs::remove_file(&marker).map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    let corruption_detected = match engine {
        P1CandidateEngine::Fts5 => rusqlite::Connection::open_with_flags(
            &marker,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .is_err(),
        P1CandidateEngine::Tantivy => tantivy::Index::open_in_dir(&index_path).is_err(),
    };
    if !corruption_detected {
        return Ok(false);
    }

    fs::remove_dir_all(&index_path).map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    build_disk_index(engine, &index_path, records)?;
    Ok(directory_size(&index_path)? > 0)
}

fn verify_concurrent_lifecycle(
    engine: P1CandidateEngine,
    records: &[P1CandidateFixtureRecord],
    scenario: P1CandidateFixtureScenario,
) -> Result<bool, P1CandidateRunnerError> {
    match engine {
        P1CandidateEngine::Fts5 => verify_fts5_concurrent_lifecycle(records, scenario),
        P1CandidateEngine::Tantivy => verify_tantivy_concurrent_lifecycle(records, scenario),
    }
}

fn verify_fts5_concurrent_lifecycle(
    records: &[P1CandidateFixtureRecord],
    scenario: P1CandidateFixtureScenario,
) -> Result<bool, P1CandidateRunnerError> {
    use std::sync::{Arc, Barrier};

    let root = tempfile::tempdir().map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    let index_path = root.path().join("concurrent");
    build_disk_index(P1CandidateEngine::Fts5, &index_path, records)?;
    let bootstrap = rusqlite::Connection::open(index_path.join("candidate.sqlite"))
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    let baseline = query_fts5(&bootstrap, scenario.query())?;
    drop(bootstrap);
    let Some(target) = baseline.first().copied() else {
        return Ok(false);
    };
    let rowid = i64::try_from(target + 1).map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    let target_record = record_at(records, target)?.clone();
    let database_path = index_path.join("candidate.sqlite");
    let barriers = Arc::new(Barrier::new(2));

    std::thread::scope(|scope| {
        let reader_barriers = Arc::clone(&barriers);
        let reader_path = database_path.clone();
        let reader = scope.spawn(
            move || -> Result<(usize, usize, usize), P1CandidateRunnerError> {
                let connection = rusqlite::Connection::open_with_flags(
                    reader_path,
                    rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
                )
                .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
                reader_barriers.wait();
                let before = query_fts5(&connection, scenario.query())?.len();
                reader_barriers.wait();
                reader_barriers.wait();
                let after_delete = query_fts5(&connection, scenario.query())?.len();
                reader_barriers.wait();
                reader_barriers.wait();
                let after_reinsert = query_fts5(&connection, scenario.query())?.len();
                Ok((before, after_delete, after_reinsert))
            },
        );
        let writer_barriers = Arc::clone(&barriers);
        let writer = scope.spawn(move || -> Result<(), P1CandidateRunnerError> {
            let connection = rusqlite::Connection::open(database_path)
                .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
            writer_barriers.wait();
            writer_barriers.wait();
            connection
                .execute("DELETE FROM candidate_fts WHERE rowid = ?1", [rowid])
                .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
            connection
                .execute("DELETE FROM candidate_visibility WHERE rowid = ?1", [rowid])
                .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
            writer_barriers.wait();
            writer_barriers.wait();
            insert_fts5_record(&connection, rowid, &target_record)?;
            writer_barriers.wait();
            Ok(())
        });
        let observations = reader
            .join()
            .map_err(|_| P1CandidateRunnerError::IndexFailure)??;
        writer
            .join()
            .map_err(|_| P1CandidateRunnerError::IndexFailure)??;
        Ok(observations.0 == baseline.len()
            && observations.1 + 1 == baseline.len()
            && observations.2 == baseline.len())
    })
}

fn build_disk_index(
    engine: P1CandidateEngine,
    path: &Path,
    records: &[P1CandidateFixtureRecord],
) -> Result<(), P1CandidateRunnerError> {
    fs::create_dir_all(path).map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    match engine {
        P1CandidateEngine::Fts5 => build_fts5_disk(path, records),
        P1CandidateEngine::Tantivy => build_tantivy_disk(path, records),
    }
}

fn build_fts5_disk(
    path: &Path,
    records: &[P1CandidateFixtureRecord],
) -> Result<(), P1CandidateRunnerError> {
    let connection = rusqlite::Connection::open(path.join("candidate.sqlite"))
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    populate_fts5(&connection, records)?;
    connection
        .execute_batch("PRAGMA optimize;")
        .map_err(|_| P1CandidateRunnerError::IndexFailure)
}

fn directory_size(path: &Path) -> Result<u64, P1CandidateRunnerError> {
    let mut bytes = 0;
    for entry in fs::read_dir(path).map_err(|_| P1CandidateRunnerError::IndexFailure)? {
        let entry = entry.map_err(|_| P1CandidateRunnerError::IndexFailure)?;
        let metadata = entry
            .metadata()
            .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
        if metadata.is_dir() {
            bytes += directory_size(&entry.path())?;
        } else if metadata.is_file() {
            bytes += metadata.len();
        }
    }
    Ok(bytes)
}

fn populate_fts5(
    connection: &rusqlite::Connection,
    records: &[P1CandidateFixtureRecord],
) -> Result<(), P1CandidateRunnerError> {
    connection
        .execute_batch(
            "CREATE VIRTUAL TABLE candidate_fts USING fts5(title, body, tags, media_type);\
             CREATE TABLE candidate_visibility (rowid INTEGER PRIMARY KEY, visible INTEGER NOT NULL, source_kind INTEGER NOT NULL);",
        )
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    connection
        .execute_batch("BEGIN IMMEDIATE;")
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    for (position, record) in records.iter().enumerate() {
        let rowid =
            i64::try_from(position + 1).map_err(|_| P1CandidateRunnerError::IndexFailure)?;
        insert_fts5_record(connection, rowid, record)?;
    }
    connection
        .execute_batch("COMMIT;")
        .map(|_| ())
        .map_err(|_| P1CandidateRunnerError::IndexFailure)
}

fn insert_fts5_record(
    connection: &rusqlite::Connection,
    rowid: i64,
    record: &P1CandidateFixtureRecord,
) -> Result<(), P1CandidateRunnerError> {
    use rusqlite::params;

    connection
        .execute(
            "INSERT INTO candidate_fts(rowid, title, body, tags, media_type) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                rowid,
                record.title(),
                record.body(),
                record.tags().join(" "),
                record.media_type().unwrap_or(""),
            ],
        )
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    connection
        .execute(
            "INSERT INTO candidate_visibility(rowid, visible, source_kind) VALUES (?1, ?2, ?3)",
            params![
                rowid,
                i64::from(matches!(
                    record.visibility(),
                    cabinet_core::performance::FixturePermissionVisibility::Visible
                )),
                source_kind_code(record.source_kind()),
            ],
        )
        .map(|_| ())
        .map_err(|_| P1CandidateRunnerError::IndexFailure)
}

fn run_tantivy(
    records: &[P1CandidateFixtureRecord],
    scenario: P1CandidateFixtureScenario,
) -> Result<Vec<usize>, P1CandidateRunnerError> {
    let fields = tantivy_candidate_fields();
    let index = tantivy::Index::create_in_ram(fields.schema.clone());
    populate_tantivy(&index, fields.clone(), records)?;
    let reader = index
        .reader()
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    query_tantivy(&index, &reader, &fields, scenario.query(), records.len())
}

fn query_tantivy(
    index: &tantivy::Index,
    reader: &tantivy::IndexReader,
    fields: &TantivyCandidateFields,
    query_text: &str,
    limit: usize,
) -> Result<Vec<usize>, P1CandidateRunnerError> {
    use tantivy::{
        collector::TopDocs,
        query::{BooleanQuery, Occur, QueryParser, TermQuery},
        schema::{IndexRecordOption, Value},
        TantivyDocument, Term,
    };

    let searcher = reader.searcher();
    let parser = QueryParser::for_index(
        index,
        vec![fields.title, fields.body, fields.tags, fields.media_type],
    );
    let text_query = parser
        .parse_query(query_text)
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    let visible_query = TermQuery::new(
        Term::from_field_bool(fields.visible, true),
        IndexRecordOption::Basic,
    );
    let query = BooleanQuery::new(vec![
        (Occur::Must, text_query),
        (Occur::Must, Box::new(visible_query)),
    ]);
    let hits = searcher
        .search(&query, &TopDocs::with_limit(limit).order_by_score())
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    hits.into_iter()
        .map(|(_, address)| {
            let document: TantivyDocument = searcher
                .doc(address)
                .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
            let position = document
                .get_first(fields.fixture_position)
                .and_then(|value| value.as_u64())
                .ok_or(P1CandidateRunnerError::IndexFailure)?;
            usize::try_from(position).map_err(|_| P1CandidateRunnerError::IndexFailure)
        })
        .collect()
}

fn measure_tantivy_mutation_samples(
    records: &[P1CandidateFixtureRecord],
    scenario: P1CandidateFixtureScenario,
    protocol: KnowledgeSearchMeasurementProtocol,
) -> Result<Vec<Duration>, P1CandidateRunnerError> {
    let fields = tantivy_candidate_fields();
    let index = tantivy::Index::create_in_ram(fields.schema.clone());
    populate_tantivy(&index, fields.clone(), records)?;
    let reader = index
        .reader()
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    let baseline = query_tantivy(&index, &reader, &fields, scenario.query(), records.len())?;
    let Some(target) = baseline.first().copied() else {
        return Err(P1CandidateRunnerError::IndexFailure);
    };
    let target_record = record_at(records, target)?.clone();
    measure_mutation_samples(protocol, || {
        let mut writer = index
            .writer::<tantivy::TantivyDocument>(50_000_000)
            .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
        writer.delete_term(tantivy::Term::from_field_u64(
            fields.fixture_position,
            target as u64,
        ));
        add_tantivy_record(&mut writer, &fields, target, &target_record)?;
        writer
            .commit()
            .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
        drop(writer);
        reader
            .reload()
            .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
        if query_tantivy(&index, &reader, &fields, scenario.query(), records.len())?
            .contains(&target)
        {
            Ok(())
        } else {
            Err(P1CandidateRunnerError::IndexFailure)
        }
    })
}

fn verify_tantivy_incremental_lifecycle(
    records: &[P1CandidateFixtureRecord],
    scenario: P1CandidateFixtureScenario,
) -> Result<bool, P1CandidateRunnerError> {
    let fields = tantivy_candidate_fields();
    let index = tantivy::Index::create_in_ram(fields.schema.clone());
    populate_tantivy(&index, fields.clone(), records)?;
    let reader = index
        .reader()
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    let baseline = query_tantivy(&index, &reader, &fields, scenario.query(), records.len())?;
    let Some(target) = baseline.first().copied() else {
        return Ok(false);
    };
    let mut writer = index
        .writer::<tantivy::TantivyDocument>(50_000_000)
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    writer.delete_term(tantivy::Term::from_field_u64(
        fields.fixture_position,
        target as u64,
    ));
    writer
        .commit()
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    drop(writer);
    reader
        .reload()
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    let after_delete = query_tantivy(&index, &reader, &fields, scenario.query(), records.len())?;
    let mut writer = index
        .writer::<tantivy::TantivyDocument>(50_000_000)
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    add_tantivy_record(&mut writer, &fields, target, record_at(records, target)?)?;
    writer
        .commit()
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    reader
        .reload()
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    let after_reinsert = query_tantivy(&index, &reader, &fields, scenario.query(), records.len())?;
    Ok(after_delete.len() + 1 == baseline.len()
        && after_reinsert.len() == baseline.len()
        && after_reinsert.contains(&target))
}

fn verify_tantivy_concurrent_lifecycle(
    records: &[P1CandidateFixtureRecord],
    scenario: P1CandidateFixtureScenario,
) -> Result<bool, P1CandidateRunnerError> {
    use std::sync::{Arc, Barrier};

    let fields = tantivy_candidate_fields();
    let index = tantivy::Index::create_in_ram(fields.schema.clone());
    populate_tantivy(&index, fields.clone(), records)?;
    let bootstrap_reader = index
        .reader()
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    let baseline = query_tantivy(
        &index,
        &bootstrap_reader,
        &fields,
        scenario.query(),
        records.len(),
    )?;
    let Some(target) = baseline.first().copied() else {
        return Ok(false);
    };
    let target_record = record_at(records, target)?.clone();
    let barriers = Arc::new(Barrier::new(2));

    std::thread::scope(|scope| {
        let reader_index = index.clone();
        let reader_fields = fields.clone();
        let reader_barriers = Arc::clone(&barriers);
        let reader = scope.spawn(
            move || -> Result<(usize, usize, usize), P1CandidateRunnerError> {
                let reader = reader_index
                    .reader()
                    .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
                reader_barriers.wait();
                let before = query_tantivy(
                    &reader_index,
                    &reader,
                    &reader_fields,
                    scenario.query(),
                    records.len(),
                )?
                .len();
                reader_barriers.wait();
                reader_barriers.wait();
                reader
                    .reload()
                    .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
                let after_delete = query_tantivy(
                    &reader_index,
                    &reader,
                    &reader_fields,
                    scenario.query(),
                    records.len(),
                )?
                .len();
                reader_barriers.wait();
                reader_barriers.wait();
                reader
                    .reload()
                    .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
                let after_reinsert = query_tantivy(
                    &reader_index,
                    &reader,
                    &reader_fields,
                    scenario.query(),
                    records.len(),
                )?
                .len();
                Ok((before, after_delete, after_reinsert))
            },
        );
        let writer_index = index.clone();
        let writer_fields = fields.clone();
        let writer_barriers = Arc::clone(&barriers);
        let writer = scope.spawn(move || -> Result<(), P1CandidateRunnerError> {
            writer_barriers.wait();
            writer_barriers.wait();
            let mut writer = writer_index
                .writer::<tantivy::TantivyDocument>(50_000_000)
                .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
            writer.delete_term(tantivy::Term::from_field_u64(
                writer_fields.fixture_position,
                target as u64,
            ));
            writer
                .commit()
                .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
            drop(writer);
            writer_barriers.wait();
            writer_barriers.wait();
            let mut writer = writer_index
                .writer::<tantivy::TantivyDocument>(50_000_000)
                .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
            add_tantivy_record(&mut writer, &writer_fields, target, &target_record)?;
            writer
                .commit()
                .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
            writer_barriers.wait();
            Ok(())
        });
        let observations = reader
            .join()
            .map_err(|_| P1CandidateRunnerError::IndexFailure)??;
        writer
            .join()
            .map_err(|_| P1CandidateRunnerError::IndexFailure)??;
        Ok(observations.0 == baseline.len()
            && observations.1 + 1 == baseline.len()
            && observations.2 == baseline.len())
    })
}

#[derive(Clone)]
struct TantivyCandidateFields {
    schema: tantivy::schema::Schema,
    title: tantivy::schema::Field,
    body: tantivy::schema::Field,
    tags: tantivy::schema::Field,
    media_type: tantivy::schema::Field,
    visible: tantivy::schema::Field,
    fixture_position: tantivy::schema::Field,
}

fn tantivy_candidate_fields() -> TantivyCandidateFields {
    use tantivy::schema::{Schema, INDEXED, STORED, TEXT};

    let mut schema_builder = Schema::builder();
    let title = schema_builder.add_text_field("title", TEXT);
    let body = schema_builder.add_text_field("body", TEXT);
    let tags = schema_builder.add_text_field("tags", TEXT);
    let media_type = schema_builder.add_text_field("media_type", TEXT);
    let visible = schema_builder.add_bool_field("visible", INDEXED);
    let fixture_position = schema_builder.add_u64_field("fixture_position", INDEXED | STORED);
    TantivyCandidateFields {
        schema: schema_builder.build(),
        title,
        body,
        tags,
        media_type,
        visible,
        fixture_position,
    }
}

fn populate_tantivy(
    index: &tantivy::Index,
    fields: TantivyCandidateFields,
    records: &[P1CandidateFixtureRecord],
) -> Result<(), P1CandidateRunnerError> {
    let mut writer = index
        .writer(50_000_000)
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    for (position, record) in records.iter().enumerate() {
        add_tantivy_record(&mut writer, &fields, position, record)?;
    }
    writer
        .commit()
        .map(|_| ())
        .map_err(|_| P1CandidateRunnerError::IndexFailure)
}

fn add_tantivy_record(
    writer: &mut tantivy::IndexWriter,
    fields: &TantivyCandidateFields,
    position: usize,
    record: &P1CandidateFixtureRecord,
) -> Result<(), P1CandidateRunnerError> {
    let mut document = tantivy::TantivyDocument::default();
    document.add_text(fields.title, record.title());
    document.add_text(fields.body, record.body());
    for tag in record.tags() {
        document.add_text(fields.tags, tag);
    }
    document.add_text(fields.media_type, record.media_type().unwrap_or(""));
    document.add_bool(
        fields.visible,
        matches!(
            record.visibility(),
            cabinet_core::performance::FixturePermissionVisibility::Visible
        ),
    );
    document.add_u64(fields.fixture_position, position as u64);
    writer
        .add_document(document)
        .map(|_| ())
        .map_err(|_| P1CandidateRunnerError::IndexFailure)
}

fn build_tantivy_disk(
    path: &Path,
    records: &[P1CandidateFixtureRecord],
) -> Result<(), P1CandidateRunnerError> {
    let fields = tantivy_candidate_fields();
    let index = tantivy::Index::create_in_dir(path, fields.schema.clone())
        .map_err(|_| P1CandidateRunnerError::IndexFailure)?;
    populate_tantivy(&index, fields, records)
}

const fn source_kind_code(kind: CandidateFixtureSourceKind) -> i64 {
    match kind {
        CandidateFixtureSourceKind::Document => 0,
        CandidateFixtureSourceKind::AssetMetadata => 1,
    }
}

fn rowid_to_position(rowid: i64) -> Result<usize, P1CandidateRunnerError> {
    let position = rowid
        .checked_sub(1)
        .ok_or(P1CandidateRunnerError::IndexFailure)?;
    usize::try_from(position).map_err(|_| P1CandidateRunnerError::IndexFailure)
}
