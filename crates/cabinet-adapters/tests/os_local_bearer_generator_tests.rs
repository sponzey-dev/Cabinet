use cabinet_adapters::os_local_bearer_generator::OsLocalBearerGenerator;
use cabinet_ports::local_bearer_credential::LocalBearerGenerator;

#[test]
fn generates_distinct_valid_opaque_bearers_without_debug_exposure() {
    let mut generator = OsLocalBearerGenerator::new();
    let first = generator.generate().unwrap();
    let second = generator.generate().unwrap();
    assert_ne!(first, second);
    assert_eq!(first.expose_for_secure_boundary().len(), 36);
    assert!(!format!("{first:?}").contains(first.expose_for_secure_boundary()));
}
