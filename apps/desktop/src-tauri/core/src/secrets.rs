//! Values that look like credentials, found with the seven patterns of
//! version 1 (`lib/secret-patterns.txt`), written out by hand so the app
//! needs no regular-expression engine:
//!
//! ```text
//! sk-(ant-|proj-)?[A-Za-z0-9_-]{20,}
//! gh[pousr]_[A-Za-z0-9]{30,}
//! github_pat_[A-Za-z0-9_]{30,}
//! AKIA[0-9A-Z]{16}
//! AIza[0-9A-Za-z_-]{35}
//! xox[abprs]-[A-Za-z0-9-]{10,}
//! -----BEGIN [A-Z ]*PRIVATE KEY-----
//! ```
//!
//! The app only reports where a match is; the value itself is never shown,
//! stored or sent anywhere.

use std::ops::Range;

fn run(bytes: &[u8], from: usize, allowed: impl Fn(u8) -> bool) -> usize {
    bytes[from..].iter().take_while(|b| allowed(**b)).count()
}

fn alnum(b: u8) -> bool {
    b.is_ascii_alphanumeric()
}

/// Byte ranges of every match in `text`, in order, without overlaps.
pub fn find(text: &str) -> Vec<Range<usize>> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if let Some(end) = match_at(bytes, i) {
            found.push(i..end);
            i = end;
        } else {
            i += 1;
        }
    }
    found
}

pub fn contains(text: &str) -> bool {
    let bytes = text.as_bytes();
    (0..bytes.len()).any(|i| match_at(bytes, i).is_some())
}

/// `text` with each match replaced by `[***]`.
pub fn redact(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for range in find(text) {
        out.push_str(&text[last..range.start]);
        out.push_str("[***]");
        last = range.end;
    }
    out.push_str(&text[last..]);
    out
}

fn match_at(b: &[u8], i: usize) -> Option<usize> {
    let rest = &b[i..];
    // sk-(ant-|proj-)?[A-Za-z0-9_-]{20,}
    if rest.starts_with(b"sk-") {
        let token = |c: u8| alnum(c) || c == b'_' || c == b'-';
        let mut starts = vec![i + 3];
        for prefix in [&b"ant-"[..], b"proj-"] {
            if rest[3..].starts_with(prefix) {
                starts.push(i + 3 + prefix.len());
            }
        }
        for start in starts {
            let n = run(b, start, token);
            if n >= 20 {
                return Some(start + n);
            }
        }
    }
    // gh[pousr]_[A-Za-z0-9]{30,}
    if rest.len() > 3 && rest.starts_with(b"gh") && b"pousr".contains(&rest[2]) && rest[3] == b'_' {
        let n = run(b, i + 4, alnum);
        if n >= 30 {
            return Some(i + 4 + n);
        }
    }
    // github_pat_[A-Za-z0-9_]{30,}
    if rest.starts_with(b"github_pat_") {
        let n = run(b, i + 11, |c| alnum(c) || c == b'_');
        if n >= 30 {
            return Some(i + 11 + n);
        }
    }
    // AKIA[0-9A-Z]{16}
    if rest.starts_with(b"AKIA") {
        let n = run(b, i + 4, |c| c.is_ascii_digit() || c.is_ascii_uppercase());
        if n >= 16 {
            return Some(i + 4 + 16);
        }
    }
    // AIza[0-9A-Za-z_-]{35}
    if rest.starts_with(b"AIza") {
        let n = run(b, i + 4, |c| alnum(c) || c == b'_' || c == b'-');
        if n >= 35 {
            return Some(i + 4 + 35);
        }
    }
    // xox[abprs]-[A-Za-z0-9-]{10,}
    if rest.len() > 4 && rest.starts_with(b"xox") && b"abprs".contains(&rest[3]) && rest[4] == b'-'
    {
        let n = run(b, i + 5, |c| alnum(c) || c == b'-');
        if n >= 10 {
            return Some(i + 5 + n);
        }
    }
    // -----BEGIN [A-Z ]*PRIVATE KEY-----
    if rest.starts_with(b"-----BEGIN ") {
        let start = i + 11;
        let n = run(b, start, |c| c.is_ascii_uppercase() || c == b' ');
        // The greedy run may have eaten "PRIVATE KEY"; look for it inside.
        let span = &b[start..start + n];
        let needle = b"PRIVATE KEY";
        for k in (0..=span.len().saturating_sub(needle.len())).rev() {
            if span[k..].starts_with(needle) && b[start + k + needle.len()..].starts_with(b"-----")
            {
                return Some(start + k + needle.len() + 5);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_pattern_of_version_1_is_found() {
        let samples = [
            "key sk-ant-abcdefghijklmnopqrstuvwxyz0123 end",
            "sk-proj-ABCDEFGHIJKLMNOPQRSTU",
            "sk-abcdefghij0123456789",
            "ghp_abcdefghijklmnopqrstuvwxyz0123456789",
            "github_pat_11ABCDEFG0123456789_abcdefghijk",
            "AKIAABCDEFGHIJKLMNOP",
            "AIzaSyA-abcdefghijklmnopqrstuvwxyz01234",
            "xoxb-1234567890-abc",
            "-----BEGIN RSA PRIVATE KEY-----",
            "-----BEGIN PRIVATE KEY-----",
            "-----BEGIN OPENSSH PRIVATE KEY-----",
        ];
        for sample in samples {
            assert!(contains(sample), "{sample}");
        }
    }

    #[test]
    fn near_misses_are_not_reported() {
        let samples = [
            "sk-short",
            "sk-ant-abcdefghijkl",
            "ghx_abcdefghijklmnopqrstuvwxyz0123456789",
            "ghp_short",
            "AKIAabcdefghijklmnop",
            "AIzaShort",
            "xoxz-1234567890",
            "-----BEGIN PUBLIC KEY-----",
            "-----BEGIN CERTIFICATE-----",
            "uma frase comum sobre tokens",
        ];
        for sample in samples {
            assert!(!contains(sample), "{sample}");
        }
    }

    #[test]
    fn redact_hides_only_the_value() {
        assert_eq!(
            redact("TOKEN=ghp_abcdefghijklmnopqrstuvwxyz0123456789 ok"),
            "TOKEN=[***] ok"
        );
        assert_eq!(redact("nada aqui"), "nada aqui");
    }
}
