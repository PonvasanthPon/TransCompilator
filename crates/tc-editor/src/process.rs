//! Bounded child-process execution and private temporary run directories.
//!
//! Children run with piped standard streams. Stdin is written from a dedicated
//! thread so a child that never reads cannot block the editor, and stdout and
//! stderr are drained continuously but retained only up to a fixed cap.

use std::env;
use std::fs;
use std::io::{self, Read, Write as _};
use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Maximum bytes retained from each child output stream.
pub(crate) const MAX_CAPTURE_BYTES: usize = 1024 * 1024;
/// Marker appended when a stream exceeded [`MAX_CAPTURE_BYTES`].
pub(crate) const TRUNCATION_MARKER: &[u8] = b"\n[output truncated at 1 MiB]";

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Captured result of one child process.
#[derive(Debug)]
pub(crate) struct ProcessOutput {
    /// Exit code, or `-1` when the child was terminated by a signal.
    pub(crate) exit_code: i32,
    /// Captured stdout, possibly followed by [`TRUNCATION_MARKER`].
    pub(crate) stdout: Vec<u8>,
    /// Captured stderr, possibly followed by [`TRUNCATION_MARKER`].
    pub(crate) stderr: Vec<u8>,
    /// True when the wall-clock timeout fired.
    pub(crate) timed_out: bool,
}

#[derive(Debug)]
struct BoundedCapture {
    bytes: Vec<u8>,
    truncated: bool,
}

impl BoundedCapture {
    fn finish(mut self) -> Vec<u8> {
        if self.truncated {
            self.bytes.extend_from_slice(TRUNCATION_MARKER);
        }
        self.bytes
    }
}

fn read_bounded(mut reader: impl Read) -> io::Result<BoundedCapture> {
    let mut bytes = Vec::with_capacity(MAX_CAPTURE_BYTES.min(64 * 1024));
    let mut chunk = [0_u8; 16 * 1024];
    let mut truncated = false;
    loop {
        let read = reader.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        let remaining = MAX_CAPTURE_BYTES.saturating_sub(bytes.len());
        if remaining == 0 {
            truncated = true;
            continue;
        }
        let keep = remaining.min(read);
        bytes.extend_from_slice(&chunk[..keep]);
        if keep < read {
            truncated = true;
        }
    }
    Ok(BoundedCapture { bytes, truncated })
}

fn join_capture(
    reader: std::thread::JoinHandle<io::Result<BoundedCapture>>,
) -> io::Result<Vec<u8>> {
    let capture = reader
        .join()
        .map_err(|_| io::Error::other("output reader thread panicked"))??;
    Ok(capture.finish())
}

/// Executes one configured command with piped streams and a wall-clock timeout.
pub(crate) fn execute_command(
    mut command: Command,
    stdin_text: &str,
    timeout: Duration,
) -> io::Result<ProcessOutput> {
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn()?;
    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(io::Error::other("child stdout pipe was not created"));
    };
    let Some(stderr) = child.stderr.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(io::Error::other("child stderr pipe was not created"));
    };
    let out_reader = std::thread::spawn(move || read_bounded(stdout));
    let err_reader = std::thread::spawn(move || read_bounded(stderr));

    if let Some(mut input) = child.stdin.take() {
        let payload = stdin_text.as_bytes().to_vec();
        // Detached on purpose: a child that never reads may keep the writer
        // blocked until the timeout kills it. Dropping `input` closes the pipe
        // so a reading child sees EOF.
        let _ = std::thread::spawn(move || {
            let _ = input.write_all(&payload);
        });
    }

    let start = Instant::now();
    let mut timed_out = false;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if start.elapsed() > timeout {
            let _ = child.kill();
            timed_out = true;
            break child.wait()?;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let stdout = join_capture(out_reader)?;
    let stderr = join_capture(err_reader)?;
    Ok(ProcessOutput {
        exit_code: status.code().unwrap_or(-1),
        stdout,
        stderr,
        timed_out,
    })
}

/// Executes an ELF64 program in an optional working directory.
pub(crate) fn execute_elf(
    path: &Path,
    directory: Option<&Path>,
    stdin_text: &str,
    timeout: Duration,
) -> io::Result<ProcessOutput> {
    let mut command = Command::new(path);
    command.arg0("program").env_clear();
    if let Some(directory) = directory {
        command.current_dir(directory);
    }
    execute_command(command, stdin_text, timeout)
}

/// A private per-run directory removed by `Drop` on success, error, or panic.
#[derive(Debug)]
pub(crate) struct TempRunDir {
    path: PathBuf,
}

impl TempRunDir {
    /// Creates a unique directory with mode `0700` under the system temp dir.
    pub(crate) fn create(tag: &str) -> io::Result<Self> {
        let parent = env::temp_dir();
        for _ in 0..32 {
            let sequence = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |duration| duration.as_nanos());
            let path = parent.join(format!(
                "r1_editor_{}_{}_{}_{tag}",
                std::process::id(),
                nanos,
                sequence
            ));
            match create_private_directory(&path) {
                Ok(()) => return Ok(Self { path }),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "could not create a unique private run directory",
        ))
    }

    /// Returns the directory path.
    #[cfg(test)]
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// Creates a private child directory and returns its path.
    pub(crate) fn create_subdir(&self, name: &str) -> io::Result<PathBuf> {
        let path = self.path.join(name);
        create_private_directory(&path)?;
        Ok(path)
    }

    /// Returns a unique path inside the private directory.
    pub(crate) fn unique_file(&self, stem: &str, extension: &str) -> PathBuf {
        let sequence = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        self.path.join(format!("{stem}_{sequence}.{extension}"))
    }
}

impl Drop for TempRunDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn create_private_directory(path: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.mode(0o700);
    builder.create(path)?;
    let permissions = fs::Permissions::from_mode(0o700);
    if let Err(error) = fs::set_permissions(path, permissions) {
        let _ = fs::remove_dir(path);
        return Err(error);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;
    use std::process::Command;
    use std::time::{Duration, Instant};

    use super::{MAX_CAPTURE_BYTES, TRUNCATION_MARKER, TempRunDir, execute_command};

    #[test]
    fn large_stdin_does_not_block_when_child_ignores_it() {
        let mut command = Command::new("sleep");
        command.arg("5");
        let payload = "x".repeat(2 * 1024 * 1024);
        let started = Instant::now();
        let output =
            execute_command(command, &payload, Duration::from_millis(200)).expect("spawn sleep");
        assert!(output.timed_out, "sleep should hit the timeout");
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "stdin write blocked the timeout loop: {:?}",
            started.elapsed()
        );
    }

    #[test]
    fn endless_stdout_is_bounded_and_marked() {
        let output = execute_command(Command::new("yes"), "", Duration::from_millis(250))
            .expect("spawn yes");
        assert!(output.timed_out, "yes should hit the timeout");
        assert!(
            output.stdout.len() <= MAX_CAPTURE_BYTES + TRUNCATION_MARKER.len(),
            "captured {} bytes",
            output.stdout.len()
        );
        assert!(output.stdout.ends_with(TRUNCATION_MARKER));
    }

    #[test]
    fn temp_run_dir_is_private_and_cleans_up_on_build_error() {
        let observed: std::path::PathBuf;
        let result: Result<(), &'static str> = {
            let dir = TempRunDir::create("build-error").expect("temp dir");
            let metadata = fs::metadata(dir.path()).expect("metadata");
            assert_eq!(metadata.permissions().mode() & 0o777, 0o700);
            assert!(dir.path().is_dir());
            observed = dir.path().to_path_buf();
            Err("assembler rejected the generated source")
        };
        assert!(result.is_err());
        assert!(
            !observed.exists(),
            "RAII guard leaked {}",
            observed.display()
        );
    }
}
