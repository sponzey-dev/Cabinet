use std::fmt;

#[derive(Clone, PartialEq, Eq)]
pub struct LocalBearerSecret(String);

impl LocalBearerSecret {
    pub fn new(value: &str) -> Result<Self, LocalBearerCredentialError> {
        if !(32..=256).contains(&value.len())
            || !value.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
            })
        {
            return Err(LocalBearerCredentialError::InvalidSecret);
        }
        Ok(Self(value.to_string()))
    }
    pub fn expose_for_secure_boundary(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for LocalBearerSecret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("LocalBearerSecret(<redacted>)")
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct PresentedLocalBearer(LocalBearerSecret);

impl PresentedLocalBearer {
    pub fn new(value: &str) -> Result<Self, LocalBearerCredentialError> {
        LocalBearerSecret::new(value).map(Self)
    }
    pub fn expose_for_secure_boundary(&self) -> &str {
        self.0.expose_for_secure_boundary()
    }
}

impl fmt::Debug for PresentedLocalBearer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("PresentedLocalBearer(<redacted>)")
    }
}

/// A secret returned only by the explicit local copy/rotate UI boundary.
#[derive(Clone, PartialEq, Eq)]
pub struct LocalBearerReveal(LocalBearerSecret);

impl LocalBearerReveal {
    pub fn from_rotated_secret(secret: LocalBearerSecret) -> Self {
        Self(secret)
    }
    pub fn expose_for_explicit_copy(&self) -> &str {
        self.0.expose_for_secure_boundary()
    }
}

impl fmt::Debug for LocalBearerReveal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("LocalBearerReveal(<redacted>)")
    }
}

pub trait LocalBearerGenerator {
    fn generate(&mut self) -> Result<LocalBearerSecret, LocalBearerCredentialPortError>;
}

pub trait LocalBearerCredentialStore {
    fn replace(&mut self, secret: LocalBearerSecret) -> Result<(), LocalBearerCredentialPortError>;
    fn matches(
        &self,
        presented: &PresentedLocalBearer,
    ) -> Result<bool, LocalBearerCredentialPortError>;
    fn revoke(&mut self) -> Result<(), LocalBearerCredentialPortError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalBearerCredentialPortError {
    Unavailable,
    CorruptedStore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalBearerCredentialError {
    InvalidSecret,
}
