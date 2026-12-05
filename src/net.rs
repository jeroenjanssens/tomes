//! One shared HTTP client for the whole crate.
//!
//! [`get`] checks the [`crate::tasks::Cancel`] token between 64 KiB chunks,
//! so a cancelled download stops mid-flight and the connection is closed.

use std::io::Read;
use std::sync::OnceLock;
use std::time::Duration;

use crate::tasks::Cancel;

static AGENT: OnceLock<ureq::Agent> = OnceLock::new();

fn agent() -> &'static ureq::Agent {
    AGENT.get_or_init(|| {
        ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(5)))
            // High global timeout: the cancel token stops downloads early anyway.
            // DevDocs' Rust docs are ~70 MB and need several minutes on slow
            // connections.
            .timeout_global(Some(Duration::from_secs(600)))
            // Short per-read timeout so the read loop can check the cancel token
            // between reads. Without this, a blocked read (server holds the body)
            // cannot be interrupted even if the token is set.
            .timeout_per_read(Some(Duration::from_millis(200)))
            .user_agent(concat!("tomes/", env!("CARGO_PKG_VERSION"), " (a terminal reader)"))
            .build()
            .into()
    })
}

/// A cancel token that is never set; for callers that don't need cancel support.
pub fn no_cancel() -> Cancel {
    crate::tasks::never_cancelled()
}

/// Download `url` and return its bytes. Checks `cancel` between 64 KiB
/// chunks, so a cancelled download stops and the connection is closed.
///
/// Returns an error when cancelled; callers that check cancel before calling
/// this won't see the error (the job just returns without sending).
pub fn get(url: &str, cancel: &Cancel) -> anyhow::Result<Vec<u8>> {
    if cancel.is_cancelled() {
        anyhow::bail!("cancelled");
    }
    let mut resp = agent().get(url).call()?;
    if cancel.is_cancelled() {
        anyhow::bail!("cancelled");
    }
    let mut reader = resp.body_mut().with_config().limit(256 * 1024 * 1024).reader();
    let mut out = Vec::new();
    let mut buf = [0u8; 65536];
    loop {
        if cancel.is_cancelled() {
            anyhow::bail!("cancelled");
        }
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => out.extend_from_slice(&buf[..n]),
            Err(e) => {
                // timeout_per_read fires ureq::Error::Timeout(PerRead), which
                // reaches us as io::Error { kind: Other, inner: ureq::Error }.
                // Treat it as a retry point: check cancel and loop.
                let is_per_read_timeout = e
                    .get_ref()
                    .and_then(|x| x.downcast_ref::<ureq::Error>())
                    .is_some_and(|ue| matches!(ue, ureq::Error::Timeout(ureq::Timeout::PerRead)));
                if is_per_read_timeout {
                    continue;
                }
                return Err(e.into());
            }
        }
    }
    Ok(out)
}
