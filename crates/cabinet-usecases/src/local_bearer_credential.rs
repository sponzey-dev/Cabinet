use cabinet_ports::local_bearer_credential::{
    LocalBearerCredentialPortError, LocalBearerCredentialStore, LocalBearerGenerator,
    LocalBearerReveal, PresentedLocalBearer,
};

#[derive(Debug, Clone, Copy, Default)]
pub struct LocalBearerCredentialLifecycle;

impl LocalBearerCredentialLifecycle {
    pub fn rotate(
        &self,
        generator: &mut impl LocalBearerGenerator,
        store: &mut impl LocalBearerCredentialStore,
    ) -> Result<LocalBearerReveal, LocalBearerCredentialLifecycleError> {
        let secret = generator.generate().map_err(map_error)?;
        store.replace(secret.clone()).map_err(map_error)?;
        Ok(LocalBearerReveal::from_rotated_secret(secret))
    }

    pub fn verify(
        &self,
        presented: &PresentedLocalBearer,
        store: &impl LocalBearerCredentialStore,
    ) -> Result<LocalBearerVerification, LocalBearerCredentialLifecycleError> {
        store
            .matches(presented)
            .map(LocalBearerVerification::from)
            .map_err(map_error)
    }

    pub fn revoke(
        &self,
        store: &mut impl LocalBearerCredentialStore,
    ) -> Result<(), LocalBearerCredentialLifecycleError> {
        store.revoke().map_err(map_error)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalBearerVerification {
    Allowed,
    Denied,
}
impl From<bool> for LocalBearerVerification {
    fn from(value: bool) -> Self {
        if value {
            Self::Allowed
        } else {
            Self::Denied
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalBearerCredentialLifecycleError {
    Unavailable,
    CorruptedStore,
}
fn map_error(value: LocalBearerCredentialPortError) -> LocalBearerCredentialLifecycleError {
    match value {
        LocalBearerCredentialPortError::Unavailable => {
            LocalBearerCredentialLifecycleError::Unavailable
        }
        LocalBearerCredentialPortError::CorruptedStore => {
            LocalBearerCredentialLifecycleError::CorruptedStore
        }
    }
}
