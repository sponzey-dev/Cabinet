#![cfg(feature = "p1-candidates")]

use std::process::Command;

#[test]
fn each_candidate_reports_a_nonzero_isolated_peak_memory_measurement() {
    for engine in ["fts5", "tantivy"] {
        let output = Command::new(env!("CARGO_BIN_EXE_p1-candidate-probe"))
            .arg(engine)
            .arg("local-10k")
            .output()
            .unwrap_or_else(|error| panic!("start {engine} probe: {error}"));

        assert!(output.status.success(), "{engine}: {output:?}");
        let stdout = String::from_utf8(output.stdout).expect("utf8 probe output");
        assert!(stdout.contains(&format!("engine={engine}")), "{stdout}");
        let peak_memory = stdout
            .lines()
            .find_map(|line| line.strip_prefix("peak_memory_bytes="))
            .expect("peak memory field")
            .parse::<u64>()
            .expect("numeric peak memory");
        assert!(peak_memory > 0, "{engine}: {stdout}");
        let package_footprint = stdout
            .lines()
            .find_map(|line| line.strip_prefix("package_footprint_packages="))
            .expect("package footprint field")
            .parse::<usize>()
            .expect("numeric package footprint");
        assert!(package_footprint > 0, "{engine}: {stdout}");
    }
}
