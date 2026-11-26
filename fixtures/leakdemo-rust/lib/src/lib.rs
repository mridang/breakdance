//! Public API under test: one internal leak, one external leak, one exposed interface.

/// A public response.
#[derive(Debug, Clone, Default)]
pub struct Response {
    pub status: u16,
}

/// Crate-private on purpose: leaks through `Client::peek`.
pub(crate) struct Internals {
    secret: u32,
}

/// A public transport trait taken by `Client::new`.
pub trait Transport {
    fn send(&self, url: &str) -> Response;
}

/// Public client.
pub struct Client {
    transport: Box<dyn Transport>,
}

impl Client {
    /// Builds a client over a transport.
    pub fn new(t: Box<dyn Transport>) -> Client {
        Client { transport: t }
    }

    /// Fine: only public types.
    pub fn fetch(&self) -> Response {
        self.transport.send("/")
    }

    /// Internal leak.
    pub fn peek(&self) -> Internals {
        Internals { secret: 0 }
    }

    /// External leak.
    pub fn headers(&self) -> dep::Headers {
        dep::Headers::default()
    }
}
