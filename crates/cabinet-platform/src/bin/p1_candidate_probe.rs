//! Isolated, development-only candidate memory probe for the P1 scorecard.

use std::{
    collections::BTreeSet,
    env,
    process::{Command, ExitCode},
};

use cabinet_core::performance::{
    KnowledgeCorpusSpecification, KnowledgeSearchConsumerBoundary, KnowledgeSearchEvidenceScenario,
    KnowledgeSearchMeasurementEnvironment, KnowledgeSearchMeasurementProtocol,
};
use cabinet_platform::{
    p1_candidate_fixture::P1CandidateCorpusMaterializer,
    p1_candidate_runner::{P1CandidateEngine, P1CandidateRunner},
};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("p1 candidate probe failed: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), &'static str> {
    let mut arguments = env::args().skip(1);
    let engine = parse_engine(arguments.next().as_deref())?;
    let corpus = parse_corpus(arguments.next().as_deref())?;
    let mode = parse_mode(arguments.next().as_deref())?;
    if arguments.next().is_some() {
        return Err("expected engine, corpus and optional mode only");
    }

    let fixture = P1CandidateCorpusMaterializer::new(corpus);
    if mode == CandidateProbeMode::Latency {
        return run_latency_probe(engine, &fixture);
    }
    let output = P1CandidateRunner::new(engine)
        .run(&fixture, KnowledgeSearchEvidenceScenario::EnglishQuery)
        .map_err(|_| "candidate run failed")?;
    let peak_memory_bytes = macos_peak_memory_bytes()?;
    let package_footprint_packages = resolved_package_footprint(engine)?;

    CandidateProcessProbeOutput {
        engine,
        corpus_fingerprint: fixture.corpus_fingerprint().as_str().to_string(),
        indexed_records: output.resource_metrics().indexed_record_count(),
        peak_memory_bytes,
        package_footprint_packages,
    }
    .write_to_stdout();
    Ok(())
}

fn run_latency_probe(
    engine: P1CandidateEngine,
    fixture: &P1CandidateCorpusMaterializer,
) -> Result<(), &'static str> {
    if cfg!(debug_assertions) {
        return Err("latency probe requires a release build");
    }
    let boundary = if fixture.specification().is_current_release_scope() {
        KnowledgeSearchConsumerBoundary::LocalUiActionToRenderModel
    } else {
        KnowledgeSearchConsumerBoundary::SharedOfflineMapperToSafeResponse
    };
    let protocol = KnowledgeSearchMeasurementProtocol::new(
        boundary,
        KnowledgeSearchMeasurementEnvironment::macos_arm64_release(),
        20,
        200,
        100,
    )
    .map_err(|_| "could not construct latency measurement protocol")?;
    let evidence = P1CandidateRunner::new(engine)
        .collect_measured_evidence(fixture, protocol)
        .map_err(|_| "candidate latency collection failed")?;
    let max_search_p95_ms = evidence
        .scenarios()
        .iter()
        .map(|scenario| scenario.evidence().search_p95_ms())
        .max()
        .ok_or("candidate latency evidence was empty")?;
    let max_commit_to_search_p95_ms = evidence
        .scenarios()
        .iter()
        .map(|scenario| scenario.evidence().commit_to_search_p95_ms())
        .max()
        .ok_or("candidate latency evidence was empty")?;

    println!("engine={}", engine_name(engine));
    println!(
        "corpus_fingerprint={}",
        fixture.corpus_fingerprint().as_str()
    );
    println!("boundary={}", boundary_name(boundary));
    println!("scenario_count={}", evidence.scenarios().len());
    println!("max_search_p95_ms={max_search_p95_ms}");
    println!("max_commit_to_search_p95_ms={max_commit_to_search_p95_ms}");
    Ok(())
}

/// Safe, aggregate candidate evidence emitted by one engine-isolated child process.
struct CandidateProcessProbeOutput {
    engine: P1CandidateEngine,
    corpus_fingerprint: String,
    indexed_records: usize,
    peak_memory_bytes: u64,
    package_footprint_packages: usize,
}

impl CandidateProcessProbeOutput {
    fn write_to_stdout(&self) {
        println!("engine={}", engine_name(self.engine));
        println!("corpus_fingerprint={}", self.corpus_fingerprint);
        println!("indexed_records={}", self.indexed_records);
        println!("peak_memory_bytes={}", self.peak_memory_bytes);
        println!(
            "package_footprint_packages={}",
            self.package_footprint_packages
        );
    }
}

fn parse_engine(value: Option<&str>) -> Result<P1CandidateEngine, &'static str> {
    match value {
        Some("fts5") => Ok(P1CandidateEngine::Fts5),
        Some("tantivy") => Ok(P1CandidateEngine::Tantivy),
        _ => Err("engine must be fts5 or tantivy"),
    }
}

fn parse_corpus(value: Option<&str>) -> Result<KnowledgeCorpusSpecification, &'static str> {
    match value {
        Some("local-10k") => Ok(KnowledgeCorpusSpecification::local_10k()),
        Some("shared-100k") => Ok(KnowledgeCorpusSpecification::shared_100k()),
        _ => Err("corpus must be local-10k or shared-100k"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CandidateProbeMode {
    Resource,
    Latency,
}

fn parse_mode(value: Option<&str>) -> Result<CandidateProbeMode, &'static str> {
    match value {
        None => Ok(CandidateProbeMode::Resource),
        Some("latency") => Ok(CandidateProbeMode::Latency),
        _ => Err("mode must be latency when specified"),
    }
}

const fn engine_name(engine: P1CandidateEngine) -> &'static str {
    match engine {
        P1CandidateEngine::Fts5 => "fts5",
        P1CandidateEngine::Tantivy => "tantivy",
    }
}

const fn boundary_name(boundary: KnowledgeSearchConsumerBoundary) -> &'static str {
    match boundary {
        KnowledgeSearchConsumerBoundary::LocalUiActionToRenderModel => "local_ui",
        KnowledgeSearchConsumerBoundary::SharedOfflineMapperToSafeResponse => "shared_offline",
    }
}

/// Counts the lockfile-resolved packages below the candidate's direct crate. This is a
/// development scorecard proxy for package footprint, not an installed-binary size claim.
fn resolved_package_footprint(engine: P1CandidateEngine) -> Result<usize, &'static str> {
    let root_package = match engine {
        P1CandidateEngine::Fts5 => "rusqlite",
        P1CandidateEngine::Tantivy => "tantivy",
    };
    let output = Command::new("cargo")
        .args([
            "tree",
            "--locked",
            "--offline",
            "--prefix",
            "depth",
            "-p",
            "cabinet-platform",
            "--features",
            "p1-candidates",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .map_err(|_| "could not inspect locked candidate package footprint")?;
    if !output.status.success() {
        return Err("locked candidate package footprint inspection failed");
    }
    let stdout = std::str::from_utf8(&output.stdout)
        .map_err(|_| "candidate package footprint output was not utf8")?;
    Ok(package_footprint_count(stdout, root_package))
}

fn package_footprint_count(tree: &str, root_package: &str) -> usize {
    let mut started = false;
    let mut packages = BTreeSet::new();
    for line in tree.lines() {
        let split = line.find(|character: char| !character.is_ascii_digit());
        let Some(split) = split else {
            continue;
        };
        let Ok(depth) = line[..split].parse::<usize>() else {
            continue;
        };
        let entry = line[split..].trim();
        if !started {
            if depth == 1 && entry.starts_with(&format!("{root_package} v")) {
                started = true;
                packages.insert(package_identity(entry));
            }
            continue;
        }
        if depth <= 1 {
            break;
        }
        packages.insert(package_identity(entry));
    }
    packages.len()
}

fn package_identity(entry: &str) -> String {
    entry
        .split_whitespace()
        .take(2)
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::package_footprint_count;

    #[test]
    fn package_footprint_counts_only_the_selected_root_subtree_without_duplicates() {
        let tree = "0cabinet-platform v0.1.0\n1rusqlite v0.40.2\n2bitflags v2.13.0\n2bitflags v2.13.0 (*)\n1tantivy v0.26.1\n2aho-corasick v1.1.4\n";

        assert_eq!(package_footprint_count(tree, "rusqlite"), 2);
        assert_eq!(package_footprint_count(tree, "tantivy"), 2);
    }
}

#[cfg(target_os = "macos")]
fn macos_peak_memory_bytes() -> Result<u64, &'static str> {
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::zeroed();
    // SAFETY: `usage` points to writable memory of the exact rusage type, and getrusage only
    // initializes that memory for the current process.
    let status = unsafe { libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) };
    if status != 0 {
        return Err("could not read process peak memory");
    }
    // SAFETY: a zero return from getrusage guarantees that it initialized `usage`.
    let usage = unsafe { usage.assume_init() };
    u64::try_from(usage.ru_maxrss).map_err(|_| "invalid process peak memory")
}

#[cfg(not(target_os = "macos"))]
fn macos_peak_memory_bytes() -> Result<u64, &'static str> {
    Err("peak-memory probe is only defined for the current macOS scope")
}
