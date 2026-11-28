use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub struct Captured {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
}

pub fn run_capture(cmd: &mut Command, timeout: Duration) -> Option<Captured> {
    run_capture_input(cmd, None, timeout)
}

pub fn run_capture_input(
    cmd: &mut Command,
    input: Option<Vec<u8>>,
    timeout: Duration,
) -> Option<Captured> {
    let mut child = cmd
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    if let Some((input, mut stdin)) = input.zip(child.stdin.take()) {
        thread::spawn(move || stdin.write_all(&input));
    }
    let mut out = child.stdout.take()?;
    let reader = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = out.read_to_end(&mut buf);
        buf
    });
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };
    let stdout = reader.join().ok()?;
    Some(Captured { status, stdout })
}

pub fn spawn_detached(cmd: &mut Command) -> std::io::Result<()> {
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    thread::spawn(move || child.wait());
    Ok(())
}

pub fn which(name: &str) -> Option<PathBuf> {
    std::env::var_os("PATH")?
        .to_str()?
        .split(':')
        .map(|dir| Path::new(dir).join(name))
        .find(|p| p.is_file() && is_executable(p))
}

fn is_executable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    p.metadata()
        .is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
}

pub fn lossy(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

pub fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Python's `Path.suffix`: "" for dotfiles and names without an extension.
pub fn suffix(p: &Path) -> String {
    p.extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default()
}

pub fn stem(p: &Path) -> String {
    p.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn move_file(src: &Path, dest: &Path) -> std::io::Result<()> {
    match rename_noreplace(src, dest) {
        Err(e) if e.raw_os_error() == Some(libc::EXDEV) => {
            copy_into_place(src, dest)?;
            std::fs::remove_file(src)
        }
        r => r,
    }
}

fn copy_into_place(src: &Path, dest: &Path) -> std::io::Result<()> {
    let part = dest.with_added_extension("part");
    copy_with_times(src, &part)
        .and_then(|()| rename_noreplace(&part, dest))
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&part);
        })
}

fn copy_with_times(src: &Path, dest: &Path) -> std::io::Result<()> {
    std::fs::copy(src, dest)?;
    let meta = src.metadata()?;
    let times = std::fs::FileTimes::new()
        .set_accessed(meta.accessed()?)
        .set_modified(meta.modified()?);
    std::fs::File::options()
        .write(true)
        .open(dest)?
        .set_times(times)
}

fn rename_noreplace(src: &Path, dest: &Path) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let from = std::ffi::CString::new(src.as_os_str().as_bytes())?;
    let to = std::ffi::CString::new(dest.as_os_str().as_bytes())?;
    let (cwd, flags) = (libc::AT_FDCWD, libc::RENAME_NOREPLACE);
    if unsafe { libc::renameat2(cwd, from.as_ptr(), cwd, to.as_ptr(), flags) } == 0 {
        return Ok(());
    }
    match std::io::Error::last_os_error() {
        e if e.raw_os_error() != Some(libc::EINVAL) => Err(e),
        _ if dest.symlink_metadata().is_ok() => Err(std::io::ErrorKind::AlreadyExists.into()),
        _ => std::fs::rename(src, dest),
    }
}

pub fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let Some(v) = std::str::from_utf8(&b[i + 1..i + 3])
                .ok()
                .and_then(|h| u8::from_str_radix(h, 16).ok())
        {
            out.push(v);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::Isolated;
    use std::fs::File;
    use std::time::SystemTime;

    #[test]
    fn run_capture_input_feeds_stdin() {
        let input = vec![b'x'; 1 << 20];
        let out = run_capture_input(
            &mut Command::new("cat"),
            Some(input.clone()),
            Duration::from_secs(10),
        )
        .unwrap();
        assert_eq!(out.stdout, input);
    }

    #[test]
    fn percent_decode_matches_encode_uri_component() {
        assert_eq!(
            percent_decode("%2Fhome%2Fa%20b%2F%C3%A6.dng"),
            "/home/a b/æ.dng"
        );
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("%zz"), "%zz");
    }

    #[test]
    fn suffix_and_stem_follow_pathlib() {
        assert_eq!(suffix(Path::new("/a/DSC1.ARW")), ".ARW");
        assert_eq!(suffix(Path::new("/a/.hidden")), "");
        assert_eq!(stem(Path::new("/a/IMG_7731D.DNG")), "IMG_7731D");
    }

    #[test]
    fn move_file_never_overwrites() {
        let iso = Isolated::new();
        let (src, dest) = (iso.root.join("a.dng"), iso.root.join("b.dng"));
        std::fs::write(&src, b"new").unwrap();
        std::fs::write(&dest, b"old").unwrap();
        let err = move_file(&src, &dest).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&dest).unwrap(), b"old");
        assert_eq!(std::fs::read(&src).unwrap(), b"new");
    }

    #[test]
    fn copy_into_place_keeps_times_and_drops_part() {
        let iso = Isolated::new();
        let (src, dest) = (iso.root.join("a.dng"), iso.root.join("b.dng"));
        std::fs::write(&src, b"raw").unwrap();
        let mtime = SystemTime::UNIX_EPOCH + Duration::from_secs(1_600_000_000);
        File::options()
            .write(true)
            .open(&src)
            .unwrap()
            .set_modified(mtime)
            .unwrap();
        copy_into_place(&src, &dest).unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"raw");
        assert_eq!(dest.metadata().unwrap().modified().unwrap(), mtime);
        assert!(!iso.root.join("b.dng.part").exists());
    }

    #[test]
    fn copy_into_place_failure_leaves_no_partial_file() {
        let iso = Isolated::new();
        let (src, taken) = (iso.root.join("a.dng"), iso.root.join("b.dng"));
        std::fs::write(&src, b"new").unwrap();
        std::fs::write(&taken, b"old").unwrap();
        let err = copy_into_place(&src, &taken).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&taken).unwrap(), b"old");
        assert!(!iso.root.join("b.dng.part").exists());

        let unreadable_regular_file = Path::new("/proc/self/mem");
        let fresh = iso.root.join("c.dng");
        assert!(copy_into_place(unreadable_regular_file, &fresh).is_err());
        assert!(!fresh.exists());
        assert!(!iso.root.join("c.dng.part").exists());
    }

    #[test]
    fn run_capture_times_out() {
        assert!(run_capture(Command::new("sleep").arg("5"), Duration::from_millis(100)).is_none());
        let out = run_capture(Command::new("echo").arg("hi"), Duration::from_secs(5)).unwrap();
        assert_eq!(out.stdout, b"hi\n");
    }
}
