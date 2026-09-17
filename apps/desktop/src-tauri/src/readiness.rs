//! Parse the canonical harness readiness line.
//!
//! Mirrors `parseReadinessLine` in
//! deepseek-harness-studio/apps/desktop/src/host-supervisor.ts.
//! The mock harness prints this exact line and the real @deepseek-ai/dsh CLI
//! is expected to do the same in M2.

const READINESS_PREFIX: &str = "dsh web: ";

/// Parse a single stdout line and return the harness URL if the line is a
/// readiness announcement, or `None` otherwise. Throws if the line is
/// recognisable as a readiness line but malformed.
pub fn parse_readiness_line(line: &str) -> Result<Option<String>, String> {
    let trimmed = line.trim_end_matches('\r');
    // Accept the prefix both with and without the trailing space so a
    // bare "dsh web:" is still recognised as a readiness line (and then
    // rejected below for having no URL, rather than silently ignored).
    let rest = if let Some(r) = trimmed.strip_prefix(READINESS_PREFIX) {
        r
    } else if let Some(r) = trimmed.strip_prefix(READINESS_PREFIX.trim_end()) {
        r
    } else {
        return Ok(None);
    };
    let token = rest.split_whitespace().next();
    let url = match token {
        Some(u) if !u.is_empty() => u,
        _ => {
            return Err(format!(
                "desktop Host readiness line has no URL: {trimmed}"
            ))
        }
    };
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err(format!(
            "desktop Host readiness URL must be http(s): {url}"
        ));
    }
    // Reject the scheme-only degenerate case ("dsh web: http://" yields an
    // empty authority — technically "starts_with http" but not a usable URL).
    let authority = url
        .trim_start_matches("http://")
        .trim_start_matches("https://");
    if authority.is_empty() || authority.starts_with('/') {
        return Err(format!(
            "desktop Host readiness URL has no host: {url}"
        ));
    }
    Ok(Some(url.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_typical_line() {
        let r = parse_readiness_line("dsh web: http://127.0.0.1:54321/")
            .unwrap()
            .unwrap();
        assert_eq!(r, "http://127.0.0.1:54321/");
    }

    #[test]
    fn ignores_non_readiness_line() {
        assert!(parse_readiness_line("starting up...").unwrap().is_none());
    }

    #[test]
    fn strips_carriage_return() {
        let r = parse_readiness_line("dsh web: http://127.0.0.1:7/\r")
            .unwrap()
            .unwrap();
        assert_eq!(r, "http://127.0.0.1:7/");
    }

    #[test]
    fn rejects_empty_url() {
        assert!(parse_readiness_line("dsh web:").is_err());
    }

    #[test]
    fn rejects_non_http_scheme() {
        assert!(parse_readiness_line("dsh web: ftp://x/").is_err());
    }
}