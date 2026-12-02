use crate::p1_candidate_runner::P1CandidateEngine;

/// Immutable P1 decision input for the owner-approved GPL/commercial dual distribution policy.
///
/// Both fixed candidates use an audited permissive or public-domain dependency family, so each
/// may be distributed through the GPL-3.0-only open-source path or a separately agreed
/// commercial path. This is a benchmark gate record, not a commercial license grant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P1CandidateLicenseCompatibilityRecord {
    engine: P1CandidateEngine,
    gpl_distribution_compatible: bool,
    separate_commercial_distribution_compatible: bool,
    workspace_rust_compatible: bool,
}

impl P1CandidateLicenseCompatibilityRecord {
    /// Records the audited compatibility of one fixed P1 candidate with both approved paths.
    pub const fn approved_dual_license(engine: P1CandidateEngine) -> Self {
        Self {
            engine,
            gpl_distribution_compatible: true,
            separate_commercial_distribution_compatible: true,
            workspace_rust_compatible: true,
        }
    }

    /// The record is usable only for the matching candidate and all required paths.
    pub fn is_approved_for(self, engine: P1CandidateEngine) -> bool {
        self.engine == engine
            && self.gpl_distribution_compatible
            && self.separate_commercial_distribution_compatible
            && self.workspace_rust_compatible
    }
}
