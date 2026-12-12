//! Hook execution requires approval for each invocation by the caller.
use anyhow::{bail, Context, Result};
use command_group::CommandGroup;
use ruvex_core::Hook;
use std::{
    io::{Read, Write},
    path::Path,
    process::{Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};

const CAPTURE_LIMIT: usize = 64 * 1024;

fn capture(mut pipe: impl Read + Send + 'static) -> mpsc::Receiver<std::io::Result<Vec<u8>>> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let result = (|| {
            let mut captured = Vec::new();
            let mut total = 0usize;
            let mut buffer = [0; 8192];
            loop {
                let count = pipe.read(&mut buffer)?;
                if count == 0 {
                    break;
                }
                total = total.saturating_add(count);
                let keep = count.min(CAPTURE_LIMIT - captured.len());
                captured.extend_from_slice(&buffer[..keep]);
            }
            if total > CAPTURE_LIMIT {
                captured.extend_from_slice(b"\n[hook output truncated]\n");
            }
            Ok(captured)
        })();
        let _ = sender.send(result);
    });
    receiver
}

pub fn execute(hook: &Hook, directory: &Path, approved: bool) -> Result<()> {
    if !approved {
        bail!("hook execution requires explicit approval");
    }
    if hook.command.is_empty() || hook.timeout_seconds == 0 || hook.timeout_seconds > 600 {
        bail!("invalid hook command or timeout");
    }
    let mut child = Command::new(&hook.command)
        .args(&hook.args)
        .current_dir(directory)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .group_spawn()
        .context("could not start approved hook")?;
    let stdout = capture(child.inner().stdout.take().context("missing hook stdout")?);
    let stderr = capture(child.inner().stderr.take().context("missing hook stderr")?);
    let deadline = Instant::now() + Duration::from_secs(hook.timeout_seconds);
    loop {
        if let Some(status) = child.try_wait()? {
            for (stream, is_error) in [(stdout, false), (stderr, true)] {
                let bytes =
                    match stream.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                        Ok(result) => result?,
                        Err(_) => {
                            let _ = child.kill();
                            bail!("hook output timed out; generated project remains available");
                        }
                    };
                if is_error {
                    std::io::stderr().write_all(&bytes)?;
                } else {
                    std::io::stdout().write_all(&bytes)?;
                }
            }
            if !status.success() {
                bail!("hook exited with {status}; generated project remains available");
            }
            return Ok(());
        }
        if Instant::now() >= deadline {
            child.kill()?;
            child.wait()?;
            bail!("hook timed out; generated project remains available");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn output_is_drained_but_memory_is_bounded() {
        let bytes = vec![b'x'; CAPTURE_LIMIT * 4];
        let result = capture(std::io::Cursor::new(bytes))
            .recv()
            .unwrap()
            .unwrap();
        assert_eq!(
            &result[..CAPTURE_LIMIT],
            vec![b'x'; CAPTURE_LIMIT].as_slice()
        );
        assert_eq!(&result[CAPTURE_LIMIT..], b"\n[hook output truncated]\n");
    }

    #[test]
    fn denied_hooks_are_not_started() {
        let hook = Hook {
            command: "nonexistent-command".into(),
            args: vec![],
            timeout_seconds: 1,
        };
        assert!(execute(&hook, Path::new("."), false)
            .unwrap_err()
            .to_string()
            .contains("approval"));
    }
}
