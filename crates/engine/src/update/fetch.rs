//! HTTPS requests for the updater: GitHub's API, the sums file, and the update itself.
//! Only https URLs are followed, redirects included.

use crate::net::connector::HttpClient;
use anyhow::{anyhow, bail, Context as _};
use bytes::Bytes;
use http::header::{ACCEPT, LOCATION, USER_AGENT};
use http::{Request, Response, Uri};
use http_body_util::{BodyExt, Empty};
use hyper::body::Incoming;
use std::path::Path;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use url::Url;

const HEADER_TIMEOUT: Duration = Duration::from_secs(30);
/// Longest wait for the next piece of a body.
const READ_TIMEOUT: Duration = Duration::from_secs(60);
const MAX_REDIRECTS: usize = 6;
/// Largest update file accepted.
pub(crate) const MAX_UPDATE_BYTES: u64 = 512 * 1024 * 1024;

fn agent() -> String {
    format!("RustiumDownloader/{} (update check)", env!("CARGO_PKG_VERSION"))
}

/// GET `url` over HTTPS, following redirects. Fails on anything but a 2xx answer.
pub(crate) async fn get(client: &HttpClient, url: &str, accept: &str) -> anyhow::Result<Response<Incoming>> {
    let mut current = Url::parse(url).with_context(|| format!("bad URL {url}"))?;
    for _ in 0..=MAX_REDIRECTS {
        if current.scheme() != "https" {
            bail!("refusing a non-HTTPS address for an update: {current}");
        }
        let uri: Uri = current.as_str().parse()?;
        let mut req = Request::get(uri).header(USER_AGENT, agent()).header(ACCEPT, accept);
        if current.host_str() == Some("api.github.com") {
            req = req.header("X-GitHub-Api-Version", "2022-11-28");
        }
        let req = req.body(Empty::<Bytes>::new())?;
        let resp = tokio::time::timeout(HEADER_TIMEOUT, client.request(req))
            .await
            .map_err(|_| anyhow!("no answer from {}", current.host_str().unwrap_or("the server")))?
            .with_context(|| format!("could not reach {}", current.host_str().unwrap_or("the server")))?;
        let status = resp.status();
        if status.is_redirection() {
            let next = resp
                .headers()
                .get(LOCATION)
                .and_then(|l| l.to_str().ok())
                .and_then(|l| current.join(l).ok())
                .ok_or_else(|| anyhow!("redirect without a usable address"))?;
            current = next;
            continue;
        }
        if !status.is_success() {
            bail!("{} answered HTTP {}", current.host_str().unwrap_or("the server"), status.as_u16());
        }
        return Ok(resp);
    }
    bail!("too many redirects")
}

/// A small body (an API answer, the sums file), at most `max` bytes.
pub(crate) async fn small(client: &HttpClient, url: &str, accept: &str, max: usize) -> anyhow::Result<Vec<u8>> {
    let mut body = get(client, url, accept).await?.into_body();
    let mut out = Vec::new();
    while let Some(frame) = tokio::time::timeout(READ_TIMEOUT, body.frame()).await.map_err(|_| anyhow!("download stalled"))? {
        if let Ok(data) = frame?.into_data() {
            if out.len() + data.len() > max {
                bail!("answer too large");
            }
            out.extend_from_slice(&data);
        }
    }
    Ok(out)
}

/// Downloads `url` to `path` and returns its SHA-256. `progress` gets the bytes so far.
pub(crate) async fn to_file(
    client: &HttpClient,
    url: &str,
    path: &Path,
    mut progress: impl FnMut(u64),
) -> anyhow::Result<[u8; 32]> {
    let mut body = get(client, url, "application/octet-stream").await?.into_body();
    let mut file = tokio::fs::File::create(path).await.with_context(|| format!("cannot write {}", path.display()))?;
    let mut ctx = ring::digest::Context::new(&ring::digest::SHA256);
    let mut done = 0u64;
    while let Some(frame) = tokio::time::timeout(READ_TIMEOUT, body.frame()).await.map_err(|_| anyhow!("download stalled"))? {
        if let Ok(data) = frame?.into_data() {
            done += data.len() as u64;
            if done > MAX_UPDATE_BYTES {
                bail!("the update is larger than expected");
            }
            ctx.update(&data);
            file.write_all(&data).await?;
            progress(done);
        }
    }
    file.flush().await?;
    file.sync_all().await?;
    let mut out = [0u8; 32];
    out.copy_from_slice(ctx.finish().as_ref());
    Ok(out)
}
