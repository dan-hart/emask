// SPDX-License-Identifier: AGPL-3.0-or-later
//! Thin helpers around `ureq` so provider code reads as plain HTTP calls.

use anyhow::anyhow;
use std::time::Duration;

/// DuckDuckGo returns an empty 403 when this includes the project URL.
pub const USER_AGENT: &str = concat!("emask/", env!("CARGO_PKG_VERSION"));

pub fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(20))
        .user_agent(USER_AGENT)
        .build()
}

/// Turn a `ureq` failure into a readable error carrying the HTTP status, a
/// trimmed response body, and a hint for the common auth failures.
pub fn describe(err: ureq::Error, what: &str) -> anyhow::Error {
    match err {
        ureq::Error::Status(code, resp) => {
            let body = resp.into_string().unwrap_or_default();
            let body = body.trim();
            let hint = match code {
                401 => "\nhint: the token was rejected — refresh it with `emask auth set <PROVIDER>`",
                403 => "\nhint: forbidden — the token may be revoked or the service blocked the request",
                429 => "\nhint: rate limited — wait a moment and try again",
                _ => "",
            };
            if body.is_empty() {
                anyhow!("{what}: HTTP {code}{hint}")
            } else {
                anyhow!("{what}: HTTP {code}: {}{hint}", truncate(body, 300))
            }
        }
        ureq::Error::Transport(t) => anyhow!("{what}: network error: {t}"),
    }
}

pub fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(max_chars).collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    use super::USER_AGENT;

    #[test]
    fn duckduckgo_user_agent_identifies_emask_without_a_url() {
        assert!(USER_AGENT.starts_with("emask/"));
        assert!(!USER_AGENT.contains("://"), "{USER_AGENT}");
    }
}
