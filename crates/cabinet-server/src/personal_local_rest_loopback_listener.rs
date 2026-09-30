//! Actual socket owner for the opt-in personal-local REST listener.

use std::net::TcpListener;

use cabinet_usecases::local_listener_lifecycle::BoundLocalEndpoint;

/// Owns one nonblocking OS-assigned IPv4 loopback socket and its socket-derived endpoint.
pub struct PersonalLocalRestLoopbackListener {
    listener: TcpListener,
    endpoint: BoundLocalEndpoint,
}

impl PersonalLocalRestLoopbackListener {
    /// Binds only `127.0.0.1:0`; callers cannot select a host, wildcard or fixed port.
    pub fn bind() -> Result<Self, PersonalLocalRestLoopbackListenerError> {
        let listener = TcpListener::bind("127.0.0.1:0")
            .map_err(|_| PersonalLocalRestLoopbackListenerError::Unavailable)?;
        listener
            .set_nonblocking(true)
            .map_err(|_| PersonalLocalRestLoopbackListenerError::Unavailable)?;
        let address = listener
            .local_addr()
            .map_err(|_| PersonalLocalRestLoopbackListenerError::Unavailable)?;
        let endpoint = BoundLocalEndpoint::new(&format!("http://127.0.0.1:{}", address.port()))
            .map_err(|_| PersonalLocalRestLoopbackListenerError::Unavailable)?;
        Ok(Self { listener, endpoint })
    }

    /// Returns only the endpoint observed from the successfully bound socket.
    pub fn endpoint(&self) -> &BoundLocalEndpoint {
        &self.endpoint
    }

    /// Confirms this owner still holds its local socket without exposing that socket to callers.
    pub fn is_bound(&self) -> bool {
        self.listener.local_addr().is_ok()
    }

    /// Clones the socket only for another adapter in this crate; ownership stays with this value.
    pub(crate) fn try_clone_for_runtime(
        &self,
    ) -> Result<TcpListener, PersonalLocalRestLoopbackListenerError> {
        self.listener
            .try_clone()
            .map_err(|_| PersonalLocalRestLoopbackListenerError::Unavailable)
    }
}

/// Content-free loopback bind failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonalLocalRestLoopbackListenerError {
    Unavailable,
}
