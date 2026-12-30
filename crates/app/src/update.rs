//! Looks for a new version of the game on GitHub, and installs it.
//!
//! The game asks GitHub one time after each start. It sends only its own name. Without internet, nothing happens.
//! The work runs beside the game in a separate thread, and the menu reads the present step.

use crate::NAME;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig};

/// The page of the releases for the players.
const PAGE: &str = concat!("https://github.com/crayonrebellion/", env!("CARGO_PKG_NAME"), "/releases/latest");
const FEED: &str = concat!("https://api.github.com/repos/crayonrebellion/", env!("CARGO_PKG_NAME"), "/releases/latest");
/// A build with the variable UPDATE_FEED asks a different address, and it installs the new version without a click.
/// Only a test of the updates needs it.
const TEST_FEED: Option<&str> = option_env!("UPDATE_FEED");
/// No file of the game is larger than this.
const LARGEST: u64 = 500 << 20;

/// A version that is newer than this game.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Release {
    pub version: String,
    pub url: String,
    pub size: u64,
    /// The SHA-256 number of the file, from GitHub.
    pub digest: String,
}

/// The present step of an update.
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Step {
    /// There is no new version, or the player does not want it now.
    #[default]
    None,
    /// The player can select this version.
    Ready(Release),
    /// The part of the file that is on this computer, from 0 to 1.
    Loading(f32),
    /// The new version is in its place. The game must end now, and the new version starts.
    Installed,
    Failed(String),
}

/// The place of this copy of the game.
#[derive(Clone, PartialEq, Debug)]
pub enum Place {
    /// The app on a Mac
    App(PathBuf),
    /// The folder of the installer for Windows
    Installed,
    /// The AppImage file on Linux
    Image(PathBuf),
    /// The game cannot replace itself here, so the player gets the web page. An example is a game that still is in the disk image.
    Other,
}

/// True if a program can make a new file in this folder.
fn is_open(folder: &Path) -> bool {
    let probe = folder.join(format!(".{NAME} {}", std::process::id()));
    File::create(&probe).is_ok() && fs::remove_file(&probe).is_ok()
}

impl Place {
    pub fn present() -> Self {
        let Ok(program) = std::env::current_exe() else { return Self::Other };
        if cfg!(target_os = "macos") {
            // The program is in "Name.app/Contents/MacOS".
            let app = program.ancestors().nth(3).filter(|p| p.extension().is_some_and(|e| e == "app"));
            return match app {
                Some(app) if app.parent().is_some_and(is_open) => Self::App(app.into()),
                _ => Self::Other,
            };
        }
        if cfg!(windows) {
            return if program.with_file_name("Uninstall.exe").exists() { Self::Installed } else { Self::Other };
        }
        match std::env::var_os("APPIMAGE").map(PathBuf::from) {
            Some(file) if file.is_file() && file.parent().is_some_and(is_open) => Self::Image(file),
            _ => Self::Other,
        }
    }

    /// The name of the file for this computer in a release.
    pub fn file() -> String {
        let name = NAME.replace(' ', "");
        if cfg!(target_os = "macos") {
            format!("{name}.dmg")
        } else if cfg!(windows) {
            format!("{name}-Setup.exe")
        } else {
            format!("{name}-{}.AppImage", if cfg!(target_arch = "aarch64") { "ARM" } else { "Intel" })
        }
    }
}

/// Reads a version such as "v1.2.0". A missing number is 0.
pub fn numbers(version: &str) -> Option<[u32; 3]> {
    let mut numbers = [0; 3];
    let mut parts = version.trim().trim_start_matches('v').split('.');
    for (number, part) in numbers.iter_mut().zip(parts.by_ref()) {
        *number = part.parse().ok()?;
    }
    parts.next().is_none().then_some(numbers)
}

/// The answer of GitHub.
#[derive(Deserialize)]
struct Answer {
    tag_name: String,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
    browser_download_url: String,
}

/// Finds a newer version in the answer of GitHub. A release without the file for this computer does not count.
pub fn find(answer: &[u8], present: &str, skipped: Option<&str>, file: &str) -> Option<Release> {
    let answer: Answer = serde_json::from_slice(answer).ok()?;
    let version = answer.tag_name.trim_start_matches('v').to_string();
    if numbers(&version)? <= numbers(present)? || skipped == Some(&version) {
        return None;
    }
    let asset = answer.assets.into_iter().find(|a| a.name == file)?;
    let digest = asset.digest?.strip_prefix("sha256:")?.to_lowercase();
    Some(Release { version, url: asset.browser_download_url, size: asset.size, digest })
}

/// Makes the connection to the internet. It uses the certificates of the system.
// The library warns that "ring" has no protection against the quantum computers of the future. The files of the game are public, so this is not important.
#[allow(deprecated)]
fn agent(feed: &str, limit: Duration) -> ureq::Agent {
    let tls = TlsConfig::builder().unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider())).root_certs(RootCerts::PlatformVerifier).build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        // Only a test uses an address without encryption.
        .https_only(feed.starts_with("https:"))
        .user_agent(NAME)
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_recv_response(Some(Duration::from_secs(20)))
        .timeout_recv_body(Some(limit))
        .build()
        .into()
}

/// The updates of the game. The usual value does nothing, and the tests use it.
#[derive(Clone)]
pub struct Updates {
    step: Arc<Mutex<Step>>,
    place: Place,
    feed: String,
    /// The folder for the file from the internet.
    folder: PathBuf,
}

impl Default for Updates {
    fn default() -> Self {
        Self::new("", Place::Other, PathBuf::new())
    }
}

impl Updates {
    pub fn new(feed: &str, place: Place, folder: PathBuf) -> Self {
        Self { step: Arc::default(), place, feed: feed.into(), folder }
    }

    /// Looks for a new version. A version for development does not look.
    pub fn start(skipped: Option<String>) -> Self {
        if cfg!(debug_assertions) && TEST_FEED.is_none() {
            return Self::default();
        }
        let updates = Self::new(TEST_FEED.unwrap_or(FEED), Place::present(), crate::settings::folder().join("update"));
        let worker = updates.clone();
        std::thread::spawn(move || {
            // The file of the last update is not necessary now.
            let _ = fs::remove_dir_all(&worker.folder);
            worker.look(env!("CARGO_PKG_VERSION"), skipped.as_deref());
            if TEST_FEED.is_some() {
                worker.install();
            }
        });
        updates
    }

    fn lock(&self) -> MutexGuard<'_, Step> {
        self.step.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn step(&self) -> Step {
        self.lock().clone()
    }

    /// The tests and the snapshots show a step without the internet.
    pub fn set(&self, step: Step) {
        *self.lock() = step;
    }

    /// True if the game can install the new version. If not, the player gets the web page.
    pub fn can_install(&self) -> bool {
        self.place != Place::Other
    }

    /// Asks GitHub for the newest version, and waits for the answer. A problem is not important to the player.
    pub fn look(&self, present: &str, skipped: Option<&str>) {
        let answer = agent(&self.feed, Duration::from_secs(20)).get(&self.feed).header("Accept", "application/vnd.github+json").call();
        let Ok(answer) = answer.and_then(|mut a| a.body_mut().read_to_vec()) else { return };
        if let Some(release) = find(&answer, present, skipped, &Place::file()) {
            self.set(Step::Ready(release));
        }
    }

    /// Closes the message, and stops the download.
    pub fn close(&self) {
        self.set(Step::None);
    }

    /// Opens the web page with the newest version, and closes the message.
    pub fn open_page(&self) {
        let program = if cfg!(target_os = "macos") { "/usr/bin/open" } else if cfg!(windows) { "explorer" } else { "xdg-open" };
        let _ = Command::new(program).arg(PAGE).spawn();
        self.close();
    }

    /// Downloads and installs the version of the message.
    pub fn install(&self) {
        let Step::Ready(release) = std::mem::replace(&mut *self.lock(), Step::Loading(0.0)) else { return self.close() };
        let worker = self.clone();
        std::thread::spawn(move || worker.run(&release));
    }

    /// Downloads and installs a version, and waits until it is ready.
    pub fn run(&self, release: &Release) {
        self.set(Step::Loading(0.0));
        let result = self.download(release).and_then(|file| match file {
            Some(file) => self.put(&file).map(|()| true),
            None => Ok(false),
        });
        match result {
            Ok(true) => self.set(Step::Installed),
            // The player stopped the download.
            Ok(false) => {}
            Err(problem) => self.set(Step::Failed(problem)),
        }
    }

    /// Gets the file, and compares it with the number from GitHub. Returns `None` if the player stopped the download.
    fn download(&self, release: &Release) -> Result<Option<PathBuf>, String> {
        let problem = "The download stopped. Look at your internet connection, and try again.";
        if release.size > LARGEST {
            return Err("The file of the new version is too large.".into());
        }
        fs::create_dir_all(&self.folder).map_err(|e| e.to_string())?;
        let path = self.folder.join(Place::file());
        let mut file = File::create(&path).map_err(|e| e.to_string())?;
        let answer = agent(&self.feed, Duration::from_secs(1800)).get(&release.url).call().map_err(|_| problem)?;
        let mut data = answer.into_body().into_reader().take(release.size + 1);
        let (mut sum, mut buffer, mut count) = (Sha256::new(), vec![0; 64 << 10], 0);
        loop {
            let length = data.read(&mut buffer).map_err(|_| problem)?;
            if length == 0 {
                break;
            }
            file.write_all(&buffer[..length]).map_err(|e| e.to_string())?;
            sum.update(&buffer[..length]);
            count += length as u64;
            match &mut *self.lock() {
                Step::Loading(part) => *part = (count as f32 / release.size.max(1) as f32).min(1.0),
                _ => return Ok(None),
            }
        }
        file.sync_all().map_err(|e| e.to_string())?;
        let digest: String = sum.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
        if count != release.size || digest != release.digest {
            return Err("The file of the new version is damaged. Try again later.".into());
        }
        Ok(Some(path))
    }

    /// Puts the new version in its place.
    fn put(&self, file: &Path) -> Result<(), String> {
        match &self.place {
            Place::App(app) => replace_app(file, app),
            // The installer waits until the game is closed. At the end, it starts the new version.
            Place::Installed => Command::new(file).args(["/S", "/UPDATE"]).spawn().map(drop).map_err(|e| e.to_string()),
            Place::Image(image) => replace_image(file, image),
            Place::Other => Err("The game cannot replace itself in this folder.".into()),
        }
    }

    /// Starts the new version after this program ends. On Windows, the installer does this.
    pub fn start_again(&self) {
        let (path, start) = match &self.place {
            Place::App(app) => (app, "/usr/bin/open \"$2\""),
            Place::Image(image) => (image, "\"$2\""),
            _ => return,
        };
        // The new version also starts when this program needs more than 20 seconds to end.
        let script = format!("for _ in $(seq 100); do kill -0 \"$1\" 2>/dev/null || break; sleep 0.2; done; exec {start}");
        let mut command = Command::new("/bin/sh");
        command.args(["-c", &script, "sh"]).arg(std::process::id().to_string()).arg(path);
        // A separate group continues when the terminal of the game closes.
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let _ = command.spawn();
    }
}

/// Runs a program of the system, and returns its text.
fn call(program: &str, values: &[&std::ffi::OsStr]) -> Result<String, String> {
    let output = Command::new(program).args(values).output().map_err(|e| format!("{program}: {e}"))?;
    if !output.status.success() {
        return Err(format!("{program}: {}", String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Copies the app from the disk image to the place of the present app.
fn replace_app(file: &Path, app: &Path) -> Result<(), String> {
    let mount = file.with_file_name("image");
    fs::create_dir_all(&mount).map_err(|e| e.to_string())?;
    call("/usr/bin/hdiutil", &["attach".as_ref(), "-nobrowse".as_ref(), "-readonly".as_ref(), "-noautoopen".as_ref(), "-mountpoint".as_ref(), mount.as_ref(), file.as_ref()])?;
    let result = copy_app(&mount.join(format!("{NAME}.app")), app);
    let _ = call("/usr/bin/hdiutil", &["detach".as_ref(), "-force".as_ref(), mount.as_ref()]);
    result
}

fn copy_app(new: &Path, app: &Path) -> Result<(), String> {
    let (draft, old) = (app.with_file_name(format!(".{NAME} new.app")), app.with_file_name(format!(".{NAME} old.app")));
    let _ = (fs::remove_dir_all(&draft), fs::remove_dir_all(&old));
    let result = (|| {
        call("/usr/bin/ditto", &[new.as_ref(), draft.as_ref()])?;
        // The new app must have the signature of the same developer as this app.
        let rule = call("/usr/bin/codesign", &["-d".as_ref(), "-r-".as_ref(), app.as_ref()])?;
        let rule = rule.lines().find_map(|line| line.split_once("designated => ")).ok_or("This app has no signature.")?.1;
        call("/usr/bin/codesign", &["--verify".as_ref(), "--strict".as_ref(), "--deep".as_ref(), format!("-R={rule}").as_ref(), draft.as_ref()])
            .map_err(|_| "The new version does not have the correct signature.")?;
        fs::rename(app, &old).map_err(|e| e.to_string())?;
        fs::rename(&draft, app).map_err(|e| {
            let _ = fs::rename(&old, app);
            e.to_string()
        })
    })();
    let _ = (fs::remove_dir_all(&draft), fs::remove_dir_all(&old));
    result
}

/// Replaces the AppImage file in one step. The program that runs now keeps the old file until it ends.
fn replace_image(file: &Path, image: &Path) -> Result<(), String> {
    let draft = image.with_file_name(format!(".{NAME} new.AppImage"));
    let result = fs::copy(file, &draft).and_then(|_| {
        #[cfg(unix)]
        fs::set_permissions(&draft, std::os::unix::fs::PermissionsExt::from_mode(0o755))?;
        fs::rename(&draft, image)
    });
    if result.is_err() {
        let _ = fs::remove_file(&draft);
    }
    result.map_err(|e| e.to_string())
}
