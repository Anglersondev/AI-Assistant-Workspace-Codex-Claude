//! Names the app accepts for project folders and skills.

use crate::error::{CoreError, Result};

const MAX_PROJECT_NAME: usize = 120;
const RESERVED: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// A folder name that works on macOS, Windows and Linux (the rules of
/// version 1): up to 120 characters, no leading `.` or `-`, no trailing `.`
/// or space, none of `\ / : * ? " < > |` or control characters, and not a
/// name Windows reserves.
pub fn validate_project_name(name: &str) -> Result<String> {
    let invalid = || CoreError::rule("project.invalid_name", name);
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.chars().count() > MAX_PROJECT_NAME {
        return Err(invalid());
    }
    if trimmed.starts_with('.') || trimmed.starts_with('-') || trimmed.ends_with('.') {
        return Err(invalid());
    }
    if trimmed
        .chars()
        .any(|c| c.is_control() || "\\/:*?\"<>|".contains(c))
    {
        return Err(invalid());
    }
    let stem = trimmed
        .split('.')
        .next()
        .unwrap_or(trimmed)
        .to_ascii_uppercase();
    if RESERVED.contains(&stem.as_str()) {
        return Err(invalid());
    }
    Ok(trimmed.to_string())
}

/// Skill names: lower-case ASCII letters, digits and single dashes, up to 64
/// characters, starting with a letter or digit. Both CLIs accept these, and
/// they are easy to type after `$` or `/`.
pub fn valid_skill_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 64
        && bytes[0].is_ascii_alphanumeric()
        && !name.ends_with('-')
        && !name.contains("--")
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

/// Turns a file name such as `REVISAR-CÓDIGO.md` into `revisar-codigo`.
pub fn skill_slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars().flat_map(char::to_lowercase) {
        let c = fold_accent(c);
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out.truncate(64);
    while out.ends_with('-') {
        out.pop();
    }
    out
}

fn fold_accent(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        'ß' => 's',
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_names_follow_the_rules_of_version_1() {
        for good in ["Meu site", "app-2026", "Café", "项目", "a.b"] {
            assert!(validate_project_name(good).is_ok(), "{good}");
        }
        for bad in [
            "",
            " ",
            ".hidden",
            "-x",
            "end.",
            "a/b",
            "a\\b",
            "a:b",
            "a*b",
            "a?b",
            "a\"b",
            "a<b",
            "a|b",
            "CON",
            "com1.txt",
            "tab\tname",
        ] {
            assert!(validate_project_name(bad).is_err(), "{bad:?}");
        }
        assert!(validate_project_name(&"x".repeat(121)).is_err());
        assert_eq!(validate_project_name("  Site  ").unwrap(), "Site");
    }

    #[test]
    fn skill_names_are_plain_and_slugs_fold_accents() {
        assert!(valid_skill_name("comece-aqui"));
        assert!(valid_skill_name("a1"));
        for bad in ["", "-a", "a-", "a--b", "A", "a_b", "á"] {
            assert!(!valid_skill_name(bad), "{bad}");
        }
        assert_eq!(skill_slug("REVISAR-CÓDIGO"), "revisar-codigo");
        assert_eq!(skill_slug("Ação rápida!"), "acao-rapida");
        assert_eq!(skill_slug("***"), "");
    }
}
