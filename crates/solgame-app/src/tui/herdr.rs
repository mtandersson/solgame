//! Herdr reserves plain secondary clicks for its own pane menu. Its 0.9.5
//! pane-info API does not expose the current routing preference, so Solgame
//! never changes it silently or guesses at an old value to restore. The user
//! may explicitly request persistent routing for the calling pane.
use std::{
    io::Read,
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[derive(Debug)]
pub(super) struct Context {
    pane: String,
}

impl Context {
    pub(super) fn detect() -> Option<Self> {
        Self::from_env(
            std::env::var("HERDR_ENV").ok().as_deref(),
            std::env::var("HERDR_PANE_ID").ok().as_deref(),
            std::env::var("HERDR_SOCKET_PATH").ok().as_deref(),
        )
    }

    fn from_env(managed: Option<&str>, pane: Option<&str>, socket: Option<&str>) -> Option<Self> {
        // The socket context is inherited by every Herdr CLI child. Never let
        // a missing context fall back to some unrelated focused session.
        socket.filter(|value| !value.is_empty() && !value.chars().any(|c| c.is_control()))?;
        let pane = pane.filter(|pane| {
            !pane.is_empty() && pane.len() <= 256 && !pane.chars().any(|c| c.is_control())
        })?;
        (managed == Some("1")).then(|| Self { pane: pane.into() })
    }
}

/// Resolve and confirm the inherited caller, not the focused pane. Once its
/// identity is verified, use that exact ID for the explicit mutation so that
/// a focus change cannot reroute the command. Herdr's public IDs aren't reused.
fn caller(output: &[u8], context: &Context) -> Result<String, &'static str> {
    let json: serde_json::Value =
        serde_json::from_slice(output).map_err(|_| "could not read current pane identity")?;
    let result = &json["result"];
    if result["type"] != "pane_current" || result["pane"]["pane_id"] != context.pane {
        return Err("could not verify the calling pane");
    }
    result["pane"]["terminal_id"]
        .as_str()
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .ok_or("could not verify the calling terminal")
}

/// No subprocess, let alone a setting write, unless the user supplied the
/// explicit startup flag and the current process has real Herdr caller context.
pub(super) fn configure(
    context: Option<&Context>,
    requested: bool,
    mut run: impl FnMut(&[&str]) -> Result<Vec<u8>, &'static str>,
) -> Result<bool, &'static str> {
    if !requested {
        return Ok(false);
    }
    let context = context.ok_or("not inside a verified Herdr pane")?;
    let terminal = caller(&run(&["pane", "current", "--current"])?, context)?;
    let acknowledgement = run(&[
        "pane",
        "input",
        "--right-click",
        "pane",
        "--pane",
        &context.pane,
    ])?;
    let ack: serde_json::Value = serde_json::from_slice(&acknowledgement)
        .map_err(|_| "could not confirm routing; check the pane settings")?;
    if ack["result"]["type"] != "ok" {
        return Err("Herdr did not acknowledge routing");
    }
    // The setter's acknowledgement confirms the routing change; confirm that
    // the same terminal is still attached to that calling pane. No API read of
    // the preference itself exists, and the explicit change is persistent.
    if caller(&run(&["pane", "current", "--current"])?, context)? != terminal {
        return Err("pane changed during routing; check its Herdr settings");
    }
    Ok(true)
}

/// Direct argv (no shell), no input, limited captured output and deadline.
/// Reading the pipe separately prevents a full pipe from deadlocking wait.
pub(super) fn cli(args: &[&str]) -> Result<Vec<u8>, &'static str> {
    const LIMIT: u64 = 64 * 1024;
    const TIMEOUT: Duration = Duration::from_secs(2);
    let mut child = Command::new("herdr")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "could not start Herdr CLI")?;
    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("could not read Herdr CLI");
    };
    let (send, receive) = mpsc::sync_channel(1);
    if thread::Builder::new()
        .spawn(move || {
            let mut data = Vec::new();
            let read = stdout.take(LIMIT + 1).read_to_end(&mut data);
            let _ = send.send(read.map(|_| data));
        })
        .is_err()
    {
        let _ = child.kill();
        let _ = child.wait();
        return Err("could not read Herdr CLI");
    }
    let deadline = Instant::now() + TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return Err("Herdr CLI failed; use the pane command manually");
                }
                let data = receive
                    .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                    .map_err(|_| "Herdr CLI timed out")?
                    .map_err(|_| "could not read Herdr CLI")?;
                if data.len() as u64 > LIMIT {
                    return Err("Herdr CLI response too large");
                }
                return Ok(data);
            }
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("Herdr CLI timed out; check the pane routing");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn context() -> Context {
        Context::from_env(Some("1"), Some("w1:p2"), Some("/socket")).unwrap()
    }
    fn reply(pane: &str, terminal: &str) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
            "result": {"type":"pane_current","pane":{"pane_id":pane,"terminal_id":terminal}}
        }))
        .unwrap()
    }

    #[test]
    fn no_opt_in_or_invalid_context_does_not_run_herdr() {
        for managed in [None, Some("0")] {
            assert!(Context::from_env(managed, Some("w1:p2"), Some("/socket")).is_none());
        }
        assert!(Context::from_env(Some("1"), None, Some("/socket")).is_none());
        assert!(Context::from_env(Some("1"), Some(""), Some("/socket")).is_none());
        assert!(Context::from_env(Some("1"), Some("w1:p2"), None).is_none());
        assert!(!configure(Some(&context()), false, |_| panic!(
            "default must not invoke CLI"
        ))
        .unwrap());
        assert!(configure(None, true, |_| panic!("not a verified pane")).is_err());
    }

    #[test]
    fn explicit_opt_in_only_sets_the_verified_calling_pane() {
        let context = context();
        let mut calls = Vec::new();
        let answers = [
            reply("w1:p2", "term-1"),
            br#"{"result":{"type":"ok"}}"#.to_vec(),
            reply("w1:p2", "term-1"),
        ];
        let mut answers = answers.into_iter();
        assert!(configure(Some(&context), true, |args| {
            calls.push(args.iter().map(|arg| arg.to_string()).collect::<Vec<_>>());
            Ok(answers.next().unwrap())
        })
        .unwrap());
        assert_eq!(
            calls,
            vec![
                ["pane", "current", "--current"].as_slice(),
                ["pane", "input", "--right-click", "pane", "--pane", "w1:p2"].as_slice(),
                ["pane", "current", "--current"].as_slice(),
            ]
        );
    }

    #[test]
    fn unexpected_identity_or_malformed_response_cannot_change_routing() {
        for answer in [
            reply("w1:p3", "term-1"),
            reply("w1:p2", ""),
            b"not json".to_vec(),
        ] {
            let mut calls = 0;
            assert!(configure(Some(&context()), true, |args| {
                calls += 1;
                assert_eq!(args, ["pane", "current", "--current"]);
                Ok(answer.clone())
            })
            .is_err());
            assert_eq!(calls, 1);
        }
    }

    #[test]
    fn disappearing_terminal_reports_failure_after_scoped_set() {
        let mut answers = [
            reply("w1:p2", "term-1"),
            br#"{"result":{"type":"ok"}}"#.to_vec(),
            reply("w1:p2", "term-2"),
        ]
        .into_iter();
        assert!(configure(Some(&context()), true, |_| Ok(answers.next().unwrap())).is_err());
    }
}
