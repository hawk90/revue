//! The `http://` / `https://` URL check shared by [`Validator::url`](super::Validator::url) and
//! the deprecated `utils::validation::url`

use std::net::{Ipv4Addr, Ipv6Addr};

/// Why a value is not an `http://` or `https://` URL
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UrlProblem {
    /// The value does not start with `http://` or `https://`
    Scheme,
    /// Whitespace or a control character, or no valid host after the scheme
    Format,
}

/// Check a non-empty value is an `http://` or `https://` URL
///
/// The value has no whitespace or control character, and the scheme is followed by an optional
/// `user@`, a host, an optional `:port`, then any path, query or fragment. The scheme is
/// matched case-insensitively (RFC 3986 §3.1). The host is a domain name of one or more
/// dot-separated labels (letters, including non-ASCII ones, digits and inner hyphens; the last
/// label not all digits), so `localhost` passes, an IPv4 address or a bracketed IPv6 address.
pub(crate) fn check_http_url(value: &str) -> Result<(), UrlProblem> {
    let Some(rest) = strip_prefix_ignore_case(value, "https://")
        .or_else(|| strip_prefix_ignore_case(value, "http://"))
    else {
        return Err(UrlProblem::Scheme);
    };
    if value.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(UrlProblem::Format);
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    if valid_host_port(host_port) {
        Ok(())
    } else {
        Err(UrlProblem::Format)
    }
}

/// `value` without `prefix`, compared ASCII case-insensitively
fn strip_prefix_ignore_case<'a>(value: &'a str, prefix: &str) -> Option<&'a str> {
    let head = value.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &value[prefix.len()..])
}

fn valid_host_port(host_port: &str) -> bool {
    // `after` is what follows the host: empty, or `:` and the port
    let (host_ok, after) = match host_port.strip_prefix('[') {
        Some(bracketed) => match bracketed.split_once(']') {
            Some((v6, after)) => (v6.parse::<Ipv6Addr>().is_ok(), after),
            None => return false,
        },
        None => {
            let host_end = host_port.rfind(':').unwrap_or(host_port.len());
            let (host, after) = host_port.split_at(host_end);
            (valid_host(host), after)
        }
    };
    host_ok && (after.is_empty() || after.strip_prefix(':').is_some_and(valid_port))
}

/// Decimal digits only, `0..=65535`
fn valid_port(port: &str) -> bool {
    !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) && port.parse::<u16>().is_ok()
}

fn valid_host(host: &str) -> bool {
    if host.parse::<Ipv4Addr>().is_ok() {
        return true;
    }
    let labels: Vec<&str> = host.split('.').collect();
    labels.iter().all(|label| valid_label(label))
        && !labels
            .last()
            .is_some_and(|tld| tld.chars().all(|c| c.is_ascii_digit()))
}

fn valid_label(label: &str) -> bool {
    !label.is_empty()
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label.chars().all(|c| c.is_alphanumeric() || c == '-')
}
