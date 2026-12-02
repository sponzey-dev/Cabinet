#![cfg(target_os = "macos")]

use cabinet_ports::local_bearer_credential::{
    LocalBearerCredentialPortError, LocalBearerCredentialStore, LocalBearerSecret,
    PresentedLocalBearer,
};
use security_framework::{
    os::macos::passwords::find_generic_password,
    passwords::{delete_generic_password, set_generic_password},
};
use security_framework_sys::base::errSecItemNotFound;

const SERVICE: &str = "com.sponzey.cabinet.local-bearer.v1";
const ACCOUNT: &str = "current";

/// Stores the single personal-local bearer in the macOS Keychain.
///
/// A missing item denies access, while Keychain failures and malformed stored
/// values fail closed through the credential-store error contract.
pub struct MacosKeychainBearerCredentialStore<B = SecurityFrameworkKeychain> {
    boundary: B,
}

impl MacosKeychainBearerCredentialStore {
    /// Builds the production store backed by Apple's Security.framework API.
    pub const fn new() -> Self {
        Self {
            boundary: SecurityFrameworkKeychain,
        }
    }
}

impl<B> MacosKeychainBearerCredentialStore<B> {
    #[cfg(test)]
    fn with_boundary(boundary: B) -> Self {
        Self { boundary }
    }
}

impl<B> LocalBearerCredentialStore for MacosKeychainBearerCredentialStore<B>
where
    B: KeychainBearerBoundary,
{
    fn replace(&mut self, secret: LocalBearerSecret) -> Result<(), LocalBearerCredentialPortError> {
        self.boundary
            .replace(secret.expose_for_secure_boundary().as_bytes())
            .map_err(map_boundary_write_error)
    }

    fn matches(
        &self,
        presented: &PresentedLocalBearer,
    ) -> Result<bool, LocalBearerCredentialPortError> {
        let stored = match self.boundary.read().map_err(map_boundary_read_error)? {
            Some(value) => value,
            None => return Ok(false),
        };
        let stored = std::str::from_utf8(&stored)
            .ok()
            .and_then(|value| LocalBearerSecret::new(value).ok())
            .ok_or(LocalBearerCredentialPortError::CorruptedStore)?;
        Ok(constant_time_equal(
            stored.expose_for_secure_boundary().as_bytes(),
            presented.expose_for_secure_boundary().as_bytes(),
        ))
    }

    fn revoke(&mut self) -> Result<(), LocalBearerCredentialPortError> {
        self.boundary.revoke().map_err(map_boundary_write_error)
    }
}

trait KeychainBearerBoundary {
    fn replace(&mut self, value: &[u8]) -> Result<(), KeychainBoundaryError>;
    fn read(&self) -> Result<Option<Vec<u8>>, KeychainBoundaryError>;
    fn revoke(&mut self) -> Result<(), KeychainBoundaryError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeychainBoundaryError {
    Unavailable,
}

/// Production-only Security.framework boundary used by the Keychain store.
pub struct SecurityFrameworkKeychain;

impl KeychainBearerBoundary for SecurityFrameworkKeychain {
    fn replace(&mut self, value: &[u8]) -> Result<(), KeychainBoundaryError> {
        set_generic_password(SERVICE, ACCOUNT, value)
            .map_err(|_| KeychainBoundaryError::Unavailable)
    }

    fn read(&self) -> Result<Option<Vec<u8>>, KeychainBoundaryError> {
        match find_generic_password(None, SERVICE, ACCOUNT) {
            Ok((value, _)) => Ok(Some(value.to_vec())),
            Err(error) if error.code() == errSecItemNotFound => Ok(None),
            Err(_) => Err(KeychainBoundaryError::Unavailable),
        }
    }

    fn revoke(&mut self) -> Result<(), KeychainBoundaryError> {
        match delete_generic_password(SERVICE, ACCOUNT) {
            Ok(()) => Ok(()),
            Err(error) if error.code() == errSecItemNotFound => Ok(()),
            Err(_) => Err(KeychainBoundaryError::Unavailable),
        }
    }
}

fn map_boundary_write_error(_: KeychainBoundaryError) -> LocalBearerCredentialPortError {
    LocalBearerCredentialPortError::Unavailable
}

fn map_boundary_read_error(_: KeychainBoundaryError) -> LocalBearerCredentialPortError {
    LocalBearerCredentialPortError::Unavailable
}
fn constant_time_equal(left: &[u8], right: &[u8]) -> bool {
    let mut difference = left.len() ^ right.len();
    for index in 0..left.len().max(right.len()) {
        difference |= usize::from(*left.get(index).unwrap_or(&0) ^ *right.get(index).unwrap_or(&0));
    }
    difference == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, rc::Rc};

    struct FakeKeychain {
        value: Result<Option<Vec<u8>>, KeychainBoundaryError>,
    }

    impl FakeKeychain {
        fn missing() -> Self {
            Self { value: Ok(None) }
        }

        fn unavailable() -> Self {
            Self {
                value: Err(KeychainBoundaryError::Unavailable),
            }
        }

        fn value(value: Vec<u8>) -> Self {
            Self {
                value: Ok(Some(value)),
            }
        }
    }

    impl KeychainBearerBoundary for FakeKeychain {
        fn replace(&mut self, _: &[u8]) -> Result<(), KeychainBoundaryError> {
            Ok(())
        }

        fn read(&self) -> Result<Option<Vec<u8>>, KeychainBoundaryError> {
            self.value.clone()
        }

        fn revoke(&mut self) -> Result<(), KeychainBoundaryError> {
            Ok(())
        }
    }

    #[derive(Clone)]
    struct PersistentFakeKeychain {
        value: Rc<RefCell<Option<Vec<u8>>>>,
    }

    impl PersistentFakeKeychain {
        fn pair() -> (Self, Self) {
            let value = Rc::new(RefCell::new(None));
            (
                Self {
                    value: value.clone(),
                },
                Self { value },
            )
        }
    }

    impl KeychainBearerBoundary for PersistentFakeKeychain {
        fn replace(&mut self, value: &[u8]) -> Result<(), KeychainBoundaryError> {
            *self.value.borrow_mut() = Some(value.to_vec());
            Ok(())
        }

        fn read(&self) -> Result<Option<Vec<u8>>, KeychainBoundaryError> {
            Ok(self.value.borrow().clone())
        }

        fn revoke(&mut self) -> Result<(), KeychainBoundaryError> {
            *self.value.borrow_mut() = None;
            Ok(())
        }
    }

    struct UnavailableMutationKeychain;

    impl KeychainBearerBoundary for UnavailableMutationKeychain {
        fn replace(&mut self, _: &[u8]) -> Result<(), KeychainBoundaryError> {
            Err(KeychainBoundaryError::Unavailable)
        }

        fn read(&self) -> Result<Option<Vec<u8>>, KeychainBoundaryError> {
            Err(KeychainBoundaryError::Unavailable)
        }

        fn revoke(&mut self) -> Result<(), KeychainBoundaryError> {
            Err(KeychainBoundaryError::Unavailable)
        }
    }

    #[test]
    fn matches_distinguishes_missing_unavailable_and_corrupt_keychain_values() {
        let presented = PresentedLocalBearer::new(&"a".repeat(32)).expect("presented bearer");

        let missing = MacosKeychainBearerCredentialStore::with_boundary(FakeKeychain::missing());
        assert_eq!(missing.matches(&presented), Ok(false));

        let unavailable =
            MacosKeychainBearerCredentialStore::with_boundary(FakeKeychain::unavailable());
        assert_eq!(
            unavailable.matches(&presented),
            Err(LocalBearerCredentialPortError::Unavailable)
        );

        let corrupt =
            MacosKeychainBearerCredentialStore::with_boundary(FakeKeychain::value(vec![0xff]));
        assert_eq!(
            corrupt.matches(&presented),
            Err(LocalBearerCredentialPortError::CorruptedStore)
        );
    }

    #[test]
    fn replace_persists_across_store_instances_and_revoke_is_idempotent() {
        let secret = LocalBearerSecret::new(&"a".repeat(32)).expect("secret");
        let presented = PresentedLocalBearer::new(&"a".repeat(32)).expect("presented bearer");
        let (first_boundary, restarted_boundary) = PersistentFakeKeychain::pair();
        let mut first = MacosKeychainBearerCredentialStore::with_boundary(first_boundary);

        first.replace(secret).expect("replace");
        let restarted = MacosKeychainBearerCredentialStore::with_boundary(restarted_boundary);
        assert_eq!(restarted.matches(&presented), Ok(true));

        first.revoke().expect("revoke");
        first.revoke().expect("idempotent revoke");
        assert_eq!(restarted.matches(&presented), Ok(false));
    }

    #[test]
    fn replace_and_revoke_fail_closed_when_keychain_is_unavailable() {
        let secret = LocalBearerSecret::new(&"a".repeat(32)).expect("secret");
        let mut store =
            MacosKeychainBearerCredentialStore::with_boundary(UnavailableMutationKeychain);

        assert_eq!(
            store.replace(secret),
            Err(LocalBearerCredentialPortError::Unavailable)
        );
        assert_eq!(
            store.revoke(),
            Err(LocalBearerCredentialPortError::Unavailable)
        );
    }
}
