//! Reads what the installed CLI version accepts, from its own `--help` and,
//! for Codex, its model catalog. Nothing here is a hard-coded list of models,
//! effort levels or permission modes (docs/decisoes.md, D-03).

use serde::{Deserialize, Serialize};

/// One model the CLI lists, with the effort levels that model declares.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ModelInfo {
    pub id: String,
    pub label: String,
    pub efforts: Vec<String>,
    pub default_effort: Option<String>,
}

/// What the interface may offer for Codex.
#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct CodexCapabilities {
    /// `-s, --sandbox` values, as listed by `codex --help`.
    pub sandbox_modes: Vec<String>,
    /// `-a, --ask-for-approval` values, as listed by `codex --help`.
    pub approval_policies: Vec<String>,
    /// Whether `-c, --config` is still listed (it is marked deprecated in 0.177.4).
    pub config_override: bool,
    /// Whether `-C, --cd` is listed.
    pub cd_flag: bool,
    /// Models from `codex debug models` with `visibility = "list"`.
    pub models: Vec<ModelInfo>,
}

/// What the interface may offer for Claude Code.
#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct ClaudeCapabilities {
    /// `--permission-mode` choices, as listed by `claude --help`.
    pub permission_modes: Vec<String>,
    /// `--effort` levels, as listed by `claude --help`.
    pub efforts: Vec<String>,
    /// Model aliases quoted in the `--model` description.
    pub model_aliases: Vec<String>,
}

/// Parses `codex --help`.
pub fn parse_codex_help(help: &str) -> CodexCapabilities {
    let sandbox = option_block(help, "--sandbox");
    let approval = option_block(help, "--ask-for-approval");
    CodexCapabilities {
        sandbox_modes: bracket_values(&sandbox),
        approval_policies: dash_values(&approval),
        config_override: has_option(help, "--config"),
        cd_flag: has_option(help, "--cd"),
        models: Vec::new(),
    }
}

#[derive(Deserialize)]
struct Catalog {
    models: Vec<CatalogModel>,
}

#[derive(Deserialize)]
struct CatalogModel {
    slug: String,
    #[serde(default)]
    display_name: Option<String>,
    #[serde(default)]
    visibility: Option<String>,
    #[serde(default)]
    default_reasoning_level: Option<String>,
    #[serde(default)]
    supported_reasoning_levels: Vec<CatalogEffort>,
}

#[derive(Deserialize)]
struct CatalogEffort {
    effort: String,
}

/// Parses `codex debug models`. Only models listed for people (`visibility`
/// `list`) are kept.
pub fn parse_codex_models(json: &str) -> Result<Vec<ModelInfo>, serde_json::Error> {
    let catalog: Catalog = serde_json::from_str(json)?;
    Ok(catalog
        .models
        .into_iter()
        .filter(|m| m.visibility.as_deref() == Some("list"))
        .filter(|m| safe_token(&m.slug))
        .map(|m| ModelInfo {
            label: m.display_name.unwrap_or_else(|| m.slug.clone()),
            efforts: m
                .supported_reasoning_levels
                .into_iter()
                .map(|e| e.effort)
                .filter(|e| safe_token(e))
                .collect(),
            default_effort: m.default_reasoning_level.filter(|e| safe_token(e)),
            id: m.slug,
        })
        .collect())
}

/// Parses `claude --help`.
pub fn parse_claude_help(help: &str) -> ClaudeCapabilities {
    let permission = option_block(help, "--permission-mode");
    let effort = option_block(help, "--effort");
    let model = option_block(help, "--model");
    ClaudeCapabilities {
        permission_modes: quoted_values(&permission, '"'),
        efforts: paren_list(&effort),
        model_aliases: quoted_values(&model, '\''),
    }
}

/// The option's line and its indented description, up to the next option.
fn option_block(help: &str, flag: &str) -> String {
    let mut lines = help.lines();
    let mut block = String::new();
    for line in lines.by_ref() {
        if is_option_line(line) && mentions_flag(line, flag) {
            block.push_str(line);
            block.push('\n');
            break;
        }
    }
    if block.is_empty() {
        return block;
    }
    for line in lines {
        if is_option_line(line) || is_section_heading(line) {
            break;
        }
        block.push_str(line);
        block.push('\n');
    }
    block
}

/// `  -a, --flag …` or `      --flag …`; not a `- value: …` list item.
fn is_option_line(line: &str) -> bool {
    let trimmed = line.trim_start();
    let mut chars = trimmed.chars();
    line.starts_with(' ')
        && chars.next() == Some('-')
        && chars
            .next()
            .is_some_and(|c| c == '-' || c.is_ascii_alphanumeric())
}

fn is_section_heading(line: &str) -> bool {
    !line.starts_with(' ') && line.trim_end().ends_with(':')
}

fn mentions_flag(line: &str, flag: &str) -> bool {
    line.split(|c: char| c.is_whitespace() || c == ',')
        .any(|word| word == flag || word.starts_with(&format!("{flag}=")))
}

fn has_option(help: &str, flag: &str) -> bool {
    help.lines()
        .any(|line| is_option_line(line) && mentions_flag(line, flag))
}

/// `[possible values: a, b, c]`
fn bracket_values(block: &str) -> Vec<String> {
    block
        .split_once("[possible values:")
        .and_then(|(_, rest)| rest.split_once(']'))
        .map(|(list, _)| split_list(list))
        .unwrap_or_default()
}

/// Clap's long form: `- value: description` lines.
fn dash_values(block: &str) -> Vec<String> {
    block
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("- "))
        .filter_map(|rest| {
            rest.split_once(':')
                .map(|(name, _)| name.trim().to_string())
        })
        .filter(|name| safe_token(name))
        .collect()
}

/// Values between `quote` characters, in order, without repeats.
fn quoted_values(block: &str, quote: char) -> Vec<String> {
    let mut values = Vec::new();
    for (index, piece) in block.split(quote).enumerate() {
        if index % 2 == 1 && safe_token(piece) && !values.iter().any(|v| v == piece) {
            values.push(piece.to_string());
        }
    }
    values
}

/// `(a, b, c)`, the first parenthesised list in the block.
fn paren_list(block: &str) -> Vec<String> {
    let flat = block.split_whitespace().collect::<Vec<_>>().join(" ");
    flat.split_once('(')
        .and_then(|(_, rest)| rest.split_once(')'))
        .map(|(list, _)| split_list(list))
        .unwrap_or_default()
}

fn split_list(list: &str) -> Vec<String> {
    list.split(',')
        .map(|v| v.trim().to_string())
        .filter(|v| safe_token(v))
        .collect()
}

/// Values that may become command-line arguments: short, plain identifiers.
pub fn safe_token(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && !value.starts_with('-')
        && value.chars().all(|c| {
            c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ':' | '/' | '[' | ']')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const CODEX_HELP: &str =
        include_str!("../../../../../../docs/evidencias/cli-2026-12-13/codex.txt");
    const CLAUDE_HELP: &str =
        include_str!("../../../../../../docs/evidencias/cli-2026-12-13/claude.txt");

    #[test]
    fn reads_codex_0_177_4_help() {
        let caps = parse_codex_help(CODEX_HELP);
        assert_eq!(
            caps.sandbox_modes,
            ["read-only", "workspace-write", "danger-full-access"]
        );
        assert_eq!(caps.approval_policies, ["on-request", "never"]);
        assert!(caps.config_override);
        assert!(caps.cd_flag);
    }

    #[test]
    fn reads_claude_2_1_346_help() {
        let caps = parse_claude_help(CLAUDE_HELP);
        assert_eq!(
            caps.permission_modes,
            [
                "acceptEdits",
                "auto",
                "bypassPermissions",
                "manual",
                "dontAsk",
                "plan"
            ]
        );
        assert_eq!(caps.efforts, ["low", "medium", "high", "xhigh", "max"]);
        assert_eq!(caps.model_aliases, ["fable", "opus", "sonnet"]);
    }

    #[test]
    fn keeps_only_listed_models_with_their_own_efforts() {
        let json = r#"{"models":[
            {"slug":"gpt-6.3-astra","display_name":"GPT-6.3-Astra","visibility":"list","default_reasoning_level":"low",
             "supported_reasoning_levels":[{"effort":"low"},{"effort":"persistent"}]},
            {"slug":"codex-auto-review","visibility":"hide","supported_reasoning_levels":[{"effort":"low"}]},
            {"slug":"gpt-5.5","visibility":"list","supported_reasoning_levels":[{"effort":"low"},{"effort":"xhigh"}]},
            {"slug":"--bad","visibility":"list"}
        ]}"#;
        let models = parse_codex_models(json).unwrap();
        assert_eq!(models.len(), 2);
        assert_eq!(models[0].id, "gpt-6.3-astra");
        assert_eq!(models[0].label, "GPT-6.3-Astra");
        assert_eq!(models[0].efforts, ["low", "persistent"]);
        assert_eq!(models[0].default_effort.as_deref(), Some("low"));
        assert_eq!(models[1].label, "gpt-5.5");
    }

    #[test]
    fn missing_options_give_empty_lists_not_guesses() {
        let caps =
            parse_claude_help("Usage: claude [options]\n\nOptions:\n  -h, --help  Display help\n");
        assert!(caps.permission_modes.is_empty());
        assert!(caps.efforts.is_empty());
        assert!(caps.model_aliases.is_empty());
        let caps = parse_codex_help("Usage: codex\n\nOptions:\n  -h, --help\n");
        assert!(!caps.config_override);
        assert!(caps.sandbox_modes.is_empty());
    }

    #[test]
    fn safe_tokens_reject_flags_spaces_and_quotes() {
        assert!(safe_token("claude-opus-4-8[1m]"));
        assert!(!safe_token("-rf"));
        assert!(!safe_token("a b"));
        assert!(!safe_token("x\"y"));
        assert!(!safe_token(""));
    }
}
