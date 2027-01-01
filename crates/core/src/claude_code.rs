//! Asks the Claude Code that the user installed, so that their Claude plan pays.
//!
//! Anthropic lets no other app sign in with a plan, but everybody may run Claude
//! Code: https://code.claude.com/docs/en/legal-and-compliance. Barre starts the
//! unchanged program and never sees its sign-in.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use barre_net::{AiAccess, AiConnection, AiError, AiProvider, Question};
use serde::Deserialize;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;
use tokio::time::timeout;

const PROGRAM: &str = if cfg!(windows) {
    "claude.exe"
} else {
    "claude"
};
/// Where its installer puts it, in the folder of the user.
const USUAL: &str = if cfg!(windows) {
    r".local\bin"
} else {
    ".local/bin"
};
const CHECK_PATIENCE: Duration = Duration::from_secs(20);
const PATIENCE: Duration = Duration::from_secs(180);
/// Far more than an answer of an AI has.
const LONGEST: usize = 4 * 1024 * 1024;
/// Otherwise a black window flashes up.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Without tools, and without anything that the user set up for their own work.
/// It can only read the text that Barre gives it and answer.
const ONLY_ANSWER: &[&str] = &[
    "-p",
    "--output-format",
    "json",
    "--safe-mode",
    "--restricted",
    "--tools",
    "",
    "--strict-mcp-config",
    "--permission-prompts",
    "none",
    "--disable-slash-commands",
    "--no-chrome",
    "--no-session-persistence",
];

/// Whether it is there and signed in. Costs the user nothing.
pub async fn connect() -> Result<AiConnection, AiError> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Status {
        logged_in: bool,
        email: Option<String>,
    }
    let program = find().ok_or(AiError::NoClaudeCode)?;
    let ran = run(&program, &["auth", "status", "--json"], "", CHECK_PATIENCE).await?;
    let status: Status = serde_json::from_slice(&ran).map_err(|_| AiError::Unclear)?;
    if !status.logged_in {
        return Err(AiError::ClaudeCodeSignedOut);
    }
    let access = AiAccess {
        provider: AiProvider::ClaudeCode,
        secret: None,
        renewal: None,
        account: status.email,
    };
    AiConnection::new(access, AiProvider::ClaudeCode.models()).ok_or(AiError::NoModel)
}

pub async fn ask(model: &str, question: &Question) -> Result<String, AiError> {
    let program = find().ok_or(AiError::NoClaudeCode)?;
    // Other programs can read the arguments. They hold no mail.
    let mut arguments = ONLY_ANSWER.to_vec();
    arguments.extend(["--model", model, "--effort", question.effort.word()]);
    arguments.extend(["--system-prompt", &question.task]);
    answer(&run(&program, &arguments, &question.text, PATIENCE).await?)
}

/// Only where programs are installed, and never in the current folder.
fn find() -> Option<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let home = std::env::home_dir().map(|home| home.join(USUAL));
    let folders = home.into_iter().chain(std::env::split_paths(&path));
    let mut programs = folders
        .filter(|folder| folder.is_absolute())
        .map(|folder| folder.join(PROGRAM));
    programs.find(|program| program.is_file())
}

/// What the program prints. It ends with this future.
async fn run(
    program: &Path,
    arguments: &[&str],
    input: &str,
    patience: Duration,
) -> Result<Vec<u8>, AiError> {
    let mut command = Command::new(program);
    command
        .args(arguments)
        // Away from folders with instructions for it.
        .current_dir(std::env::temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(windows)]
    command.creation_flags(CREATE_NO_WINDOW);
    let mut child = command.spawn().map_err(|_| AiError::NoClaudeCode)?;
    let mut into = child.stdin.take().ok_or(AiError::Unreachable)?;
    let stdout = child.stdout.take().ok_or(AiError::Unreachable)?;
    let talk = async {
        let write = async {
            // It may end early, and then its answer says why.
            let _ = into.write_all(input.as_bytes()).await;
            drop(into);
            Ok::<(), AiError>(())
        };
        let wait = async { child.wait().await.map_err(|_| AiError::Unreachable) };
        let (_, output, _) = tokio::try_join!(write, bounded_output(stdout), wait)?;
        Ok(output)
    };
    timeout(patience, talk)
        .await
        .map_err(|_| AiError::Unreachable)?
}

async fn bounded_output(stdout: impl AsyncRead + Unpin) -> Result<Vec<u8>, AiError> {
    let mut bytes = Vec::new();
    stdout
        .take(LONGEST as u64 + 1)
        .read_to_end(&mut bytes)
        .await
        .map_err(|_| AiError::Unreachable)?;
    // Returning before EOF also drops the child, rather than waiting on a
    // process whose pipe Barre no longer reads.
    if bytes.len() > LONGEST {
        return Err(AiError::Unclear);
    }
    Ok(bytes)
}

fn answer(printed: &[u8]) -> Result<String, AiError> {
    #[derive(Deserialize)]
    struct Answer {
        subtype: String,
        #[serde(default)]
        is_error: bool,
        #[serde(default)]
        result: String,
        api_error_status: Option<u16>,
    }
    let answer: Answer = serde_json::from_slice(printed).map_err(|_| AiError::Unclear)?;
    if answer.subtype == "success" && !answer.is_error {
        return match answer.result.trim() {
            "" => Err(AiError::Unclear),
            text => Ok(text.to_owned()),
        };
    }
    // It gives no status if it never got to ask.
    let says = |words: &str| answer.result.contains(words);
    let limit = says("limit reached") || says("hit your limit");
    // It may end with "|" and the time of the reset.
    let reset = || answer.result.rsplit_once('|')?.1.trim().parse().ok();
    Err(match answer.api_error_status {
        Some(401 | 403) => AiError::ClaudeCodeSignedOut,
        None if says("/login") => AiError::ClaudeCodeSignedOut,
        Some(429) => AiError::Plan(reset()),
        None if limit => AiError::Plan(reset()),
        Some(413) => AiError::TooLong,
        Some(500..=599) => AiError::Busy,
        _ => AiError::Unclear,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn output_is_bounded_while_the_process_is_writing() {
        let bytes = vec![b'x'; LONGEST + 2];
        let mut reader = &bytes[..];
        assert_eq!(bounded_output(&mut reader).await, Err(AiError::Unclear));
        assert_eq!(reader.len(), 1);
        assert_eq!(
            bounded_output(&bytes[..LONGEST]).await.unwrap().len(),
            LONGEST
        );
    }

    #[test]
    fn only_a_finished_answer_counts() {
        let good = br#"{"type":"result","subtype":"success","is_error":false,"result":" Hi\n"}"#;
        assert_eq!(answer(good).as_deref(), Ok("Hi"));
        let limit = br#"{"subtype":"success","is_error":true,"result":"x","api_error_status":429}"#;
        assert_eq!(answer(limit), Err(AiError::Plan(None)));
        let reset = br#"{"subtype":"success","is_error":true,"result":"Claude AI usage limit reached|1800000000"}"#;
        assert_eq!(answer(reset), Err(AiError::Plan(Some(1_800_000_000))));
        let out = br#"{"subtype":"success","is_error":true,"result":"Please run /login"}"#;
        assert_eq!(answer(out), Err(AiError::ClaudeCodeSignedOut));
        let turns = br#"{"subtype":"error_max_turns","is_error":true}"#;
        assert_eq!(answer(turns), Err(AiError::Unclear));
        assert_eq!(answer(b"Not logged in"), Err(AiError::Unclear));
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn a_program_reads_the_text_and_not_from_the_arguments() {
        let sort = PathBuf::from(std::env::var_os("SystemRoot").unwrap());
        let sort = sort.join(r"System32\sort.exe");
        // More than a pipe holds, so both sides have to go on at once.
        let text = "a line of the mail\r\n".repeat(20_000);
        let printed = run(&sort, &[], &text, PATIENCE).await.unwrap();
        assert_eq!(printed, text.as_bytes());
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn a_program_that_hangs_is_stopped() {
        let ping = PathBuf::from(std::env::var_os("SystemRoot").unwrap());
        let ping = ping.join(r"System32\PING.EXE");
        let soon = Duration::from_millis(200);
        let ran = run(&ping, &["-n", "30", "127.0.0.1"], "", soon).await;
        assert_eq!(ran.err(), Some(AiError::Unreachable));
    }
}
