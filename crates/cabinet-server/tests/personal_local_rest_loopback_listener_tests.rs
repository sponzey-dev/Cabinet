use std::net::TcpStream;

use cabinet_server::personal_local_rest_loopback_listener::PersonalLocalRestLoopbackListener;

#[test]
fn binds_only_an_os_assigned_ipv4_loopback_endpoint_while_the_owner_is_alive() {
    let listener = PersonalLocalRestLoopbackListener::bind().expect("loopback bind");
    let endpoint = listener.endpoint().as_str();

    assert!(listener.is_bound());
    assert!(endpoint.starts_with("http://127.0.0.1:"));
    assert_ne!(endpoint, "http://127.0.0.1:0");
    let address = endpoint.strip_prefix("http://").expect("scheme");
    TcpStream::connect(address).expect("actual listener accepts loopback connect");
}
