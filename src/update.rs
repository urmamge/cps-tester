//! Updates from the GitHub releases. It checks when the app opens, downloads a newer version next
//! to the app and goes in on a restart, or the next time it's opened.
//!
//! Downloads go through curl, which Windows and nearly every Linux distro come with. If it can't
//! check or download for any reason it tries again next time, without saying anything.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

const RELEASES: &str = "https://github.com/urmamge/cps-tester/releases";
/// The other half signs the files in release.yml.
const PUBLIC_KEY: &str = "RWTvc5lXpIK+k2EOVoxojrMr9RTABtOWvjtX4choJzgNLQSpl+yxusky";
const NAME: &str = if cfg!(windows) { "CPS-Tester.exe" } else { "cps-tester-linux-x64" };

#[derive(Clone)]
pub struct Updater {
    /// The file an update replaces.
    app: PathBuf,
    releases: String,
    key: &'static str,
    version: &'static str,
}

impl Updater {
    /// None for dev builds. CPS_TESTER_RELEASES points it at a test release instead, which still
    /// has to be signed.
    pub fn new() -> Option<Self> {
        let releases = std::env::var("CPS_TESTER_RELEASES").ok();
        if cfg!(debug_assertions) && releases.is_none() {
            return None;
        }
        Some(Self {
            app: std::env::current_exe().ok()?,
            releases: releases.unwrap_or_else(|| RELEASES.into()),
            key: PUBLIC_KEY,
            version: env!("CARGO_PKG_VERSION"),
        })
    }

    fn beside(&self, ending: &str) -> PathBuf {
        let mut p = self.app.clone().into_os_string();
        p.push(ending);
        p.into()
    }

    fn staged(&self) -> (PathBuf, PathBuf) {
        (self.beside(".update"), self.beside(".update.minisig"))
    }

    /// Downloads a newer version if there is one. True once it's ready to go in.
    pub fn fetch(&self) -> bool {
        // Windows can't delete the old exe while it's still closing
        let _ = fs::remove_file(self.beside(".old"));

        let Some(sig) = curl(&format!("{}/latest/download/{NAME}.minisig", self.releases), None) else { return false };
        let Some(version) = signed_version(&sig).filter(|v| newer(v, self.version)) else { return false };
        let (staged, staged_sig) = self.staged();
        if fs::read_to_string(&staged_sig).is_ok_and(|s| s == sig) && self.waiting() {
            return true;
        }

        let part = self.beside(&format!(".{}.part", std::process::id()));
        let url = format!("{}/download/v{version}/{NAME}", self.releases);
        // no point downloading it if this folder can't be written to
        let ready = fs::write(&part, "").is_ok()
            && curl(&url, Some(&part)).is_some()
            && fs::read(&part).is_ok_and(|bytes| self.verify(&bytes, &sig))
            && executable(&part)
            && fs::write(&staged_sig, &sig).is_ok()
            && fs::rename(&part, &staged).is_ok();
        let _ = fs::remove_file(&part);
        ready
    }

    /// Is there a downloaded update that's signed and newer than this version?
    fn waiting(&self) -> bool {
        let (staged, sig) = self.staged();
        match (fs::read(staged), fs::read_to_string(sig)) {
            (Ok(bytes), Ok(sig)) => self.verify(&bytes, &sig),
            _ => false,
        }
    }

    /// Puts a downloaded update in place and starts it. True if this copy should close.
    pub fn install(&self) -> bool {
        let (staged, sig) = self.staged();
        if !staged.exists() {
            return false;
        }
        if !self.waiting() {
            let _ = fs::remove_file(staged);
            let _ = fs::remove_file(sig);
            return false;
        }
        self.swap() && self.restart()
    }

    fn restart(&self) -> bool {
        let mut new = Command::new(&self.app);
        // Turns this process into the new version. A separate one can get closed along with this
        // one, depending on what started it.
        #[cfg(unix)]
        {
            let _ = std::os::unix::process::CommandExt::exec(&mut new);
            false
        }
        #[cfg(not(unix))]
        new.spawn().is_ok()
    }

    fn swap(&self) -> bool {
        let (staged, sig) = self.staged();
        let old = self.beside(".old");
        // Windows won't overwrite an exe that's running, but it can be renamed
        if cfg!(windows) && fs::rename(&self.app, &old).is_err() {
            return false;
        }
        if fs::rename(&staged, &self.app).is_err() {
            if cfg!(windows) {
                let _ = fs::rename(&old, &self.app);
            }
            return false;
        }
        let _ = fs::remove_file(sig);
        true
    }

    /// The signed comment names the version and file, so an older release or the other system's
    /// file doesn't pass.
    fn verify(&self, bytes: &[u8], sig: &str) -> bool {
        use minisign_verify::{PublicKey, Signature};
        let (Ok(key), Ok(signature)) = (PublicKey::from_base64(self.key), Signature::decode(sig)) else { return false };
        key.verify(bytes, &signature, false).is_ok() && signed_version(sig).is_some_and(|v| newer(&v, self.version))
    }
}

/// The version from a signature's "cps-tester v1.2.3 <file>" comment, if it's for this system.
fn signed_version(sig: &str) -> Option<String> {
    let comment = sig.lines().find_map(|l| l.strip_prefix("trusted comment: "))?;
    let version = comment.strip_prefix("cps-tester v")?.strip_suffix(NAME)?.trim_end();
    parse(version).map(|_| version.to_string())
}

fn parse(version: &str) -> Option<[u32; 3]> {
    let parts: Option<Vec<u32>> = version.split('.').map(|p| p.parse().ok()).collect();
    parts?.try_into().ok()
}

fn newer(a: &str, b: &str) -> bool {
    parse(a).zip(parse(b)).is_some_and(|(a, b)| a > b)
}

fn executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).is_ok()
    }
    #[cfg(not(unix))]
    path.exists()
}

/// Gets a page as text, or saves it to a file.
fn curl(url: &str, to: Option<&Path>) -> Option<String> {
    #[cfg(windows)]
    let mut cmd = {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut cmd = Command::new(PathBuf::from(std::env::var_os("SystemRoot")?).join("System32/curl.exe"));
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd
    };
    #[cfg(not(windows))]
    let mut cmd = Command::new("curl");
    cmd.args(["-fsSL", "--connect-timeout", "15", "--max-time", "300", "--max-filesize", "50000000"]);
    if let Some(path) = to {
        cmd.arg("-o").arg(path);
    }
    let out = cmd.arg(url).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Checks in the background and calls `ready` if there's an update to restart into.
pub fn start(updater: Updater, ready: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(2));
        if updater.fetch() {
            ready();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};

    /// fixtures/ is signed with a key that's only for these tests.
    const TEST_KEY: &str = include_str!("../fixtures/test.pub");

    fn fixture(name: &str) -> Vec<u8> {
        fs::read(Path::new("fixtures").join(name)).unwrap()
    }

    /// Serves fixtures/ the way GitHub serves a release, with `file` in place of the download.
    fn fake_github(file: Vec<u8>) -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut lines = BufReader::new(&stream).lines().map_while(Result::ok).take_while(|l| !l.is_empty());
                let request = lines.next().unwrap_or_default();
                lines.for_each(drop);
                let (status, body) = match request.split(' ').nth(1) {
                    Some(p) if p == format!("/latest/download/{NAME}.minisig") => ("200 OK", fixture(&format!("{NAME}.minisig"))),
                    Some(p) if p == format!("/download/v99.0.0/{NAME}") => ("200 OK", file.clone()),
                    _ => ("404 Not Found", vec![]),
                };
                let _ = write!(&stream, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                let _ = (&stream).write_all(&body);
            }
        });
        url
    }

    fn updater(test: &str, releases: String, version: &'static str) -> Updater {
        let dir = std::env::temp_dir().join(format!("cps-tester-{test}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let app = dir.join(NAME);
        fs::write(&app, "old version").unwrap();
        Updater { app, releases, key: TEST_KEY.trim(), version }
    }

    fn files(u: &Updater) -> usize {
        fs::read_dir(u.app.parent().unwrap()).unwrap().count()
    }

    #[test]
    fn versions() {
        assert!(newer("0.2.0", "0.1.0"));
        assert!(newer("1.10.0", "1.9.2"));
        assert!(!newer("0.1.0", "0.1.0"));
        assert!(!newer("0.1.0", "0.2.0"));
        assert!(!newer("0.2.0-beta", "0.1.0"));
    }

    #[test]
    fn downloads_and_swaps() {
        let u = updater("swap", fake_github(fixture(NAME)), "0.1.0");
        assert!(u.fetch());
        assert_eq!(fs::read(&u.app).unwrap(), b"old version");
        assert!(u.fetch(), "already downloaded");
        assert!(u.swap());
        assert_eq!(fs::read(&u.app).unwrap(), fixture(NAME));
        assert!(!u.waiting());
        assert_eq!(files(&u), if cfg!(windows) { 2 } else { 1 });
    }

    #[test]
    fn changed_download_is_thrown_away() {
        let u = updater("changed", fake_github(b"something else".to_vec()), "0.1.0");
        assert!(!u.fetch());
        assert_eq!(files(&u), 1);
    }

    #[test]
    fn same_version_and_no_release() {
        let u = updater("same", fake_github(fixture(NAME)), "99.0.0");
        assert!(!u.fetch());
        let u = updater("none", "http://127.0.0.1:9".into(), "0.1.0");
        assert!(!u.fetch());
        assert_eq!(files(&u), 1);
    }

    #[test]
    fn folder_that_cant_be_written_to() {
        let mut u = updater("folder", fake_github(fixture(NAME)), "0.1.0");
        u.app = u.app.with_file_name("missing").join(NAME);
        assert!(!u.fetch());
    }

    /// A newer version put there by hand shouldn't be replaced by an older waiting update.
    #[test]
    fn old_waiting_update_is_dropped() {
        let mut u = updater("stale", fake_github(fixture(NAME)), "0.1.0");
        assert!(u.fetch());
        u.version = "100.0.0";
        assert!(!u.install());
        assert_eq!((fs::read(&u.app).unwrap(), files(&u)), (b"old version".to_vec(), 1));
    }

    #[test]
    fn other_systems_file_doesnt_pass() {
        let other = if cfg!(windows) { "cps-tester-linux-x64" } else { "CPS-Tester.exe" };
        let sig = String::from_utf8(fixture(&format!("{other}.minisig"))).unwrap();
        assert!(!updater("other", String::new(), "0.1.0").verify(&fixture(other), &sig));
    }
}
