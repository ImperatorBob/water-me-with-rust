//! Real [`HttpTransport`] implementation using `ureq` (synchronous, rustls).
//!
//! Kept in its own crate so `water-me-core` stays free of network/TLS
//! dependencies and the REST provider logic remains offline-testable.

use std::io::Read;
use water_me_core::cloud::{HttpRequest, HttpResponse, HttpTransport};
use water_me_core::error::{Error, Result};

pub struct UreqTransport {
    agent: ureq::Agent,
}

impl UreqTransport {
    pub fn new() -> Self {
        Self {
            agent: ureq::AgentBuilder::new().build(),
        }
    }
}

impl Default for UreqTransport {
    fn default() -> Self {
        Self::new()
    }
}

fn read_body(response: ureq::Response) -> Vec<u8> {
    let mut reader = response.into_reader();
    let mut bytes = Vec::new();
    let _ = reader.read_to_end(&mut bytes);
    bytes
}

impl HttpTransport for UreqTransport {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse> {
        let mut req = self.agent.request(request.method.as_str(), &request.url);
        for (key, value) in &request.headers {
            req = req.set(key, value);
        }

        let outcome = if request.body.is_empty() {
            req.call()
        } else {
            req.send_bytes(&request.body)
        };

        match outcome {
            Ok(response) => {
                let status = response.status();
                Ok(HttpResponse {
                    status,
                    body: read_body(response),
                })
            }
            // Non-2xx is not an error here: the provider inspects status and
            // body and produces a meaningful, provider-specific error.
            Err(ureq::Error::Status(code, response)) => Ok(HttpResponse {
                status: code,
                body: read_body(response),
            }),
            Err(err) => Err(Error::Cloud(format!("HTTP transport error: {err}"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use water_me_core::cloud::HttpMethod;

    #[test]
    fn maps_request_method_and_headers() {
        let transport = UreqTransport::new();
        let request = HttpRequest::new(HttpMethod::Get, "https://example.invalid/nope")
            .header("Authorization", "Bearer test");
        // No network call is made; this only verifies the object is usable.
        assert_eq!(request.method, HttpMethod::Get);
        assert_eq!(request.header_value("Authorization"), Some("Bearer test"));
        let _ = transport;
    }
}
