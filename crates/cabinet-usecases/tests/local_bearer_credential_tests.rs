use cabinet_ports::local_bearer_credential::{
    LocalBearerCredentialPortError, LocalBearerCredentialStore, LocalBearerGenerator,
    LocalBearerSecret, PresentedLocalBearer,
};
use cabinet_usecases::local_bearer_credential::{
    LocalBearerCredentialLifecycle, LocalBearerCredentialLifecycleError, LocalBearerVerification,
};

#[test]
fn rotate_replaces_old_secret_and_revoke_denies_it_immediately() {
    let old = secret('a');
    let new = secret('b');
    let mut generator = Generator(Some(new.clone()));
    let mut store = Store(Some(old.clone()));
    let lifecycle = LocalBearerCredentialLifecycle;
    let reveal = lifecycle.rotate(&mut generator, &mut store).unwrap();
    assert_eq!(
        reveal.expose_for_explicit_copy(),
        new.expose_for_secure_boundary()
    );
    assert!(!format!("{reveal:?}").contains(new.expose_for_secure_boundary()));
    assert_eq!(
        lifecycle
            .verify(
                &PresentedLocalBearer::new(old.expose_for_secure_boundary()).unwrap(),
                &store
            )
            .unwrap(),
        LocalBearerVerification::Denied
    );
    lifecycle.revoke(&mut store).unwrap();
    assert_eq!(
        lifecycle
            .verify(
                &PresentedLocalBearer::new(new.expose_for_secure_boundary()).unwrap(),
                &store
            )
            .unwrap(),
        LocalBearerVerification::Denied
    );
}

#[test]
fn unavailable_generator_or_store_fails_closed_without_a_reveal() {
    let lifecycle = LocalBearerCredentialLifecycle;
    assert_eq!(
        lifecycle
            .rotate(&mut Generator(None), &mut Store(None))
            .unwrap_err(),
        LocalBearerCredentialLifecycleError::Unavailable
    );
    let mut generator = Generator(Some(secret('c')));
    assert_eq!(
        lifecycle
            .rotate(&mut generator, &mut UnavailableStore)
            .unwrap_err(),
        LocalBearerCredentialLifecycleError::Unavailable
    );
}

struct Generator(Option<LocalBearerSecret>);
impl LocalBearerGenerator for Generator {
    fn generate(&mut self) -> Result<LocalBearerSecret, LocalBearerCredentialPortError> {
        self.0
            .take()
            .ok_or(LocalBearerCredentialPortError::Unavailable)
    }
}
struct Store(Option<LocalBearerSecret>);
impl LocalBearerCredentialStore for Store {
    fn replace(&mut self, secret: LocalBearerSecret) -> Result<(), LocalBearerCredentialPortError> {
        self.0 = Some(secret);
        Ok(())
    }
    fn matches(
        &self,
        presented: &PresentedLocalBearer,
    ) -> Result<bool, LocalBearerCredentialPortError> {
        Ok(self.0.as_ref().is_some_and(|secret| {
            secret.expose_for_secure_boundary() == presented.expose_for_secure_boundary()
        }))
    }
    fn revoke(&mut self) -> Result<(), LocalBearerCredentialPortError> {
        self.0 = None;
        Ok(())
    }
}
struct UnavailableStore;
impl LocalBearerCredentialStore for UnavailableStore {
    fn replace(&mut self, _: LocalBearerSecret) -> Result<(), LocalBearerCredentialPortError> {
        Err(LocalBearerCredentialPortError::Unavailable)
    }
    fn matches(&self, _: &PresentedLocalBearer) -> Result<bool, LocalBearerCredentialPortError> {
        Err(LocalBearerCredentialPortError::Unavailable)
    }
    fn revoke(&mut self) -> Result<(), LocalBearerCredentialPortError> {
        Err(LocalBearerCredentialPortError::Unavailable)
    }
}
fn secret(character: char) -> LocalBearerSecret {
    LocalBearerSecret::new(&character.to_string().repeat(32)).unwrap()
}
