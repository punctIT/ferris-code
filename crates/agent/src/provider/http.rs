use common::LimitOf;
use reqwest::{RequestBuilder, Response};

use crate::provider::problem::Problem;
use crate::provider::{Endpoint, Failure, Heard, limits};

pub(super) trait Reader {
    fn is_over(&self) -> bool;
    fn read(&mut self, bytes: &[u8]) -> Result<String, Failure>;
}

pub(super) fn with_key(request: RequestBuilder, endpoint: &Endpoint) -> RequestBuilder {
    match &endpoint.key {
        Some(key) => request.bearer_auth(key.reveal()),
        None => request,
    }
}

pub(super) async fn send(request: RequestBuilder) -> Result<Response, Failure> {
    let response = request.send().await.map_err(|err| {
        if err.is_builder() {
            Failure::Refused("The key or the address has characters that can't be sent.".into())
        } else {
            Failure::Unreachable
        }
    })?;
    if response.status().is_success() {
        return Ok(response);
    }
    let status = response.status().as_u16();
    let asked = limits::wait(response.headers());
    let body = response.bytes().await.unwrap_or_default();
    let problem = Problem::read(&body);
    let wait = asked.or_else(|| problem.wait());
    Err(Failure::of(status, wait, &problem.message, &problem.code))
}

pub(super) async fn body(request: RequestBuilder) -> Result<Vec<u8>, Failure> {
    let bytes = send(request).await?.bytes().await;
    Ok(bytes.map_err(|_| Failure::Cut)?.into())
}

pub(super) async fn listen(
    mut response: Response,
    requests: LimitOf,
    reader: &mut (impl Reader + Send),
    hear: &mut (dyn FnMut(Heard) + Send),
) -> Result<(), Failure> {
    hear(Heard::Started {
        limits: limits::read(response.headers(), requests),
    });
    while !reader.is_over() {
        match response.chunk().await {
            Ok(Some(bytes)) => {
                let text = reader.read(&bytes)?;
                if !text.is_empty() {
                    hear(Heard::Text(text));
                }
            }
            Ok(None) | Err(_) => break,
        }
    }
    Ok(())
}
