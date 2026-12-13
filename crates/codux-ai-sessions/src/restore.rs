//! Builds the shell command that resumes a session in its originating CLI tool.
//! Single source of truth shared by the desktop "open" action and the remote
//! `ai.session` `restore` op so the two never drift on tool-specific flags.

use crate::AISessionSummary;

/// Resume command for `session`, e.g. `claude --resume <id>` / `codex resume <id>`.
/// Mirrors the per-tool flags the desktop has always used.
pub fn session_restore_command(session: &AISessionSummary) -> String {
    let tool = session.source.to_lowercase();
    let id = session
        .external_session_id
        .as_deref()
        .filter(|id| !id.trim().is_empty())
        .unwrap_or(&session.session_key);
    let tool = if tool.contains("codex") {
        "codex"
    } else if tool.contains("claude") {
        "claude"
    } else if tool.contains("agy") || tool.contains("antigravity") {
        return format!("agy resume {}", shell_quote(id));
    } else if tool == "omp" || tool.contains("oh my pi") {
        "omp"
    } else if tool.contains("opencode") {
        "opencode"
    } else if tool.contains("mimo") {
        "mimo"
    } else if tool.contains("kiro") {
        "kiro"
    } else if tool.contains("codewhale") || tool.contains("deepseek") {
        "codewhale"
    } else if tool.contains("kimi") {
        return "kimi".to_string();
    } else {
        "codex"
    };
    format!("{} {}", resume_prefix(tool).unwrap(), shell_quote(id))
}

fn resume_prefix(tool: &str) -> Option<&'static str> {
    Some(match tool {
        "codex" => "codex resume",
        "claude" => "claude --resume",
        "agy" => "agy --conversation",
        "omp" => "omp --resume",
        "opencode" => "opencode --session",
        "mimo" => "mimo --session",
        "kiro" => "kiro-cli --resume-id",
        "codewhale" => "codewhale resume",
        "kimi" => "kimi --session",
        "pi" => "pi --session",
        "joi" => "joi --session",
        _ => return None,
    })
}

/// A saved runtime binding must address one exact session, even on shells
/// with different quoting rules. Never run saved command text or a fallback CLI.
pub fn runtime_session_restore_command(tool: &str, id: &str) -> Option<String> {
    if id.is_empty()
        || id.len() > 512
        || id.starts_with('-')
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':'))
    {
        return None;
    }
    Some(format!("{} {id}", resume_prefix(tool)?))
}

#[cfg(test)]
#[test]
fn runtime_resume_requires_a_known_tool_and_one_literal_session_argument() {
    for (tool, prefix) in [
        ("codex", "codex resume"),
        ("claude", "claude --resume"),
        ("agy", "agy --conversation"),
        ("opencode", "opencode --session"),
        ("kiro", "kiro-cli --resume-id"),
        ("kimi", "kimi --session"),
    ] {
        assert_eq!(
            runtime_session_restore_command(tool, "s_123-4"),
            Some(format!("{prefix} s_123-4"))
        );
    }
    for id in [
        "", " ", "--last", "a;b", "a\nb", "x && y", "$x", "a'b", "%PATH%",
    ] {
        assert_eq!(runtime_session_restore_command("codex", id), None);
    }
    assert_eq!(runtime_session_restore_command("other", "s-1"), None);
}

fn shell_quote(value: &str) -> String {
    if value
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | '/' | ':' | '='))
    {
        value.to_string()
    } else {
        format!("'{}'", value.replace('\'', "'\\''"))
    }
}
