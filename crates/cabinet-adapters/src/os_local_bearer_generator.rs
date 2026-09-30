use cabinet_ports::local_bearer_credential::{
    LocalBearerCredentialPortError, LocalBearerGenerator, LocalBearerSecret,
};

/// Generates a personal-local opaque bearer from UUID v4 OS-backed randomness.
#[derive(Debug, Clone, Copy, Default)]
pub struct OsLocalBearerGenerator;

impl OsLocalBearerGenerator {
    pub const fn new() -> Self {
        Self
    }
}

impl LocalBearerGenerator for OsLocalBearerGenerator {
    fn generate(&mut self) -> Result<LocalBearerSecret, LocalBearerCredentialPortError> {
        LocalBearerSecret::new(&uuid::Uuid::new_v4().to_string())
            .map_err(|_| LocalBearerCredentialPortError::Unavailable)
    }
}
