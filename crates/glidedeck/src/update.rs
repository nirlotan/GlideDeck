//! "About GlideDeck" and "Check for updates".
//!
//! The update check asks GitHub for the latest release (the only time
//! GlideDeck goes online, and only when you click), compares versions, and
//! downloads the installer for this platform (the .msi on Windows, the .dmg
//! on macOS). Requests go through the system's `curl`, which ships with
//! Windows 10+ and macOS.
//!
//! "Update" then installs it without the user running an installer:
//!
//! - **macOS**: the new app is checked (Apple's signature, the same developer
//!   team as the running app, the release's SHA-256), copied next to the
//!   running bundle, and swapped in when GlideDeck closes. The old version
//!   goes to the Trash and the new one opens.
//! - **Windows**: the .msi is checked (the release's SHA-256, and the same
//!   Authenticode signer as the running program once releases are signed),
//!   and when GlideDeck closes Windows Installer upgrades it with a progress
//!   bar only, then GlideDeck opens again. The installer is per-machine, so
//!   Windows asks for permission once.
//!
//! Where that isn't possible (the app runs from a read-only place, or from a
//! build folder), the installer is downloaded to the Downloads folder for the
//! user to run, as before. Either way the file is the release's own .dmg or
//! .msi, fetched from its GitHub download address.

use crate::app::GlideDeckApp;
use crate::theme::{self, icon};
use eframe::egui::{self, RichText};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub const REPO_URL: &str = "https://github.com/nirlotan/GlideDeck";
/// Where to support GlideDeck: a README section, so payment links can change
/// without a new release.
pub const SUPPORT_URL: &str = "https://github.com/nirlotan/GlideDeck#support-glidedeck";
const LATEST_API: &str = "https://api.github.com/repos/nirlotan/GlideDeck/releases/latest";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, PartialEq)]
pub enum UpdateState {
    Idle,
    Checking,
    UpToDate { latest: String },
    Available { version: String, notes_url: String, asset: Option<Asset> },
    Downloading { version: String, name: String },
    Downloaded { version: String, path: PathBuf },
    /// An in-place update on its way: downloading, checking, getting ready.
    Preparing { version: String, step: String },
    /// Checked and waiting: closing GlideDeck installs it and opens the new version.
    Ready { version: String, plan: InstallPlan },
    Failed(String),
}

/// A release file for this platform.
#[derive(Clone, Debug, PartialEq)]
pub struct Asset {
    pub name: String,
    pub url: String,
    /// The release's `<name>.sha256` file, when it has one.
    pub sha256_url: Option<String>,
}

/// What finishes an update once GlideDeck has closed.
#[allow(dead_code)] // each variant is built on one system only
#[derive(Clone, Debug, PartialEq)]
pub enum InstallPlan {
    /// macOS: `staged` (a checked copy of the new app) takes the place of `bundle`.
    MacSwap { staged: PathBuf, bundle: PathBuf },
    /// Windows: Windows Installer upgrades from `msi`, then `exe` starts again.
    WindowsMsi { msi: PathBuf, exe: PathBuf },
}

/// The About / update window and its background work.
pub struct Updater {
    pub open: bool,
    state: Arc<Mutex<UpdateState>>,
    /// The user chose "Restart": the update installs when the window closes.
    restart: bool,
}

impl Default for Updater {
    fn default() -> Self {
        Updater { open: false, state: Arc::new(Mutex::new(UpdateState::Idle)), restart: false }
    }
}

impl Updater {
    pub fn state(&self) -> UpdateState {
        self.state.lock().map(|s| s.clone()).unwrap_or(UpdateState::Idle)
    }

    fn set(state: &Arc<Mutex<UpdateState>>, s: UpdateState) {
        if let Ok(mut g) = state.lock() {
            *g = s;
        }
    }

    /// Asks GitHub for the latest release, in the background.
    pub fn check(&self, ctx: &egui::Context) {
        let state = self.state.clone();
        Self::set(&state, UpdateState::Checking);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = curl(&["-sSfL", "--max-time", "20", "-H", "Accept: application/vnd.github+json", LATEST_API]).and_then(|body| {
                let v: Value = serde_json::from_slice(&body).map_err(|e| format!("unexpected reply from GitHub: {e}"))?;
                Ok(evaluate(&v, VERSION))
            });
            Self::set(&state, result.unwrap_or_else(|e| UpdateState::Failed(format!("Couldn't check for updates: {e}"))));
            ctx.request_repaint();
        });
    }

    /// Downloads an available update, checks it and gets it ready to install on restart.
    pub fn update(&self, ctx: &egui::Context) {
        let UpdateState::Available { version, asset: Some(asset), .. } = self.state() else { return };
        let state = self.state.clone();
        let step = |s: &str| Self::set(&state, UpdateState::Preparing { version: version.clone(), step: s.to_owned() });
        step(&format!("Downloading {}…", asset.name));
        let ctx = ctx.clone();
        let state = self.state.clone();
        std::thread::spawn(move || {
            let step = |s: &str| {
                Self::set(&state, UpdateState::Preparing { version: version.clone(), step: s.to_owned() });
                ctx.request_repaint();
            };
            let result = prepare(&asset, &version, &step);
            Self::set(
                &state,
                match result {
                    Ok(plan) => UpdateState::Ready { version: version.clone(), plan },
                    Err(e) => UpdateState::Failed(format!("Couldn't update: {e}")),
                },
            );
            ctx.request_repaint();
        });
    }

    /// "Restart" was chosen: install when the window closes.
    pub fn restart_when_closed(&mut self) {
        self.restart = true;
    }

    /// The close was called off (unsaved work, and the user chose to stay).
    pub fn cancel_restart(&mut self) {
        self.restart = false;
    }

    /// The window is closing. If a restart was asked for, hand the ready update to a
    /// small background helper that waits for GlideDeck to exit, installs and reopens it.
    pub fn finish_on_exit(&mut self) {
        if !std::mem::take(&mut self.restart) {
            return;
        }
        if let UpdateState::Ready { plan, .. } = self.state()
            && let Err(e) = plan.install_after_exit(std::process::id())
        {
            log::error!("could not start the update: {e}");
        }
    }

    /// Downloads the installer of an available update to the Downloads folder.
    pub fn download(&self, ctx: &egui::Context) {
        let UpdateState::Available { version, asset: Some(Asset { name, url, .. }), .. } = self.state() else { return };
        let state = self.state.clone();
        Self::set(&state, UpdateState::Downloading { version: version.clone(), name: name.clone() });
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let dir = downloads_dir();
            let path = dir.join(&name);
            let part = dir.join(format!("{name}.part"));
            let out = part.to_string_lossy().into_owned();
            let result = std::fs::create_dir_all(&dir)
                .map_err(|e| e.to_string())
                .and_then(|_| curl(&["-sSfL", "--max-time", "900", "-o", &out, &url]))
                .and_then(|_| std::fs::rename(&part, &path).map_err(|e| e.to_string()));
            match result {
                Ok(()) => Self::set(&state, UpdateState::Downloaded { version, path }),
                Err(e) => {
                    let _ = std::fs::remove_file(&part);
                    Self::set(&state, UpdateState::Failed(format!("Couldn't download the update: {e}")));
                }
            }
            ctx.request_repaint();
        });
    }
}

/// Runs `curl` and returns its output (without flashing a console window on Windows).
pub(crate) fn curl(args: &[&str]) -> Result<Vec<u8>, String> {
    let mut cmd = std::process::Command::new("curl");
    cmd.args(args).arg("-A").arg(format!("GlideDeck/{VERSION}"));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let out = cmd.output().map_err(|e| format!("could not run curl: {e}"))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        Err(if err.is_empty() { "no connection".into() } else { err })
    }
}

fn downloads_dir() -> PathBuf {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
    match home {
        Some(h) if h.join("Downloads").is_dir() => h.join("Downloads"),
        Some(h) => h,
        None => std::env::temp_dir(),
    }
}

/// "v0.1.6" or "0.1.6" → (0, 1, 6).
pub fn parse_version(s: &str) -> Option<(u64, u64, u64)> {
    let s = s.trim().trim_start_matches(['v', 'V']);
    let core = s.split(['-', '+']).next()?;
    let mut it = core.split('.').map(|p| p.parse::<u64>().ok());
    Some((it.next()??, it.next().flatten().unwrap_or(0), it.next().flatten().unwrap_or(0)))
}

/// The installer for this platform among a release's assets: (name, url).
pub fn pick_asset(assets: &[(String, String)], os: &str, arch: &str) -> Option<(String, String)> {
    let lower = |s: &str| s.to_lowercase();
    match os {
        "windows" => {
            let msi: Vec<&(String, String)> = assets.iter().filter(|(n, _)| lower(n).ends_with(".msi")).collect();
            // Prefer the versioned file over the stable-name copy.
            msi.iter().find(|(n, _)| lower(n) != "glidedeck-x64.msi").or(msi.first()).map(|a| (*a).clone())
        }
        "macos" => {
            let dmg: Vec<&(String, String)> = assets.iter().filter(|(n, _)| lower(n).ends_with(".dmg")).collect();
            let wants: &[&str] = if arch == "aarch64" { &["arm64", "aarch64", "apple-silicon", "applesilicon"] } else { &["x86_64", "x64", "intel"] };
            let others: &[&str] = if arch == "aarch64" { &["x86_64", "x64", "intel"] } else { &["arm64", "aarch64", "apple-silicon"] };
            dmg.iter()
                .find(|(n, _)| wants.iter().any(|w| lower(n).contains(w)))
                .or_else(|| dmg.iter().find(|(n, _)| !others.iter().any(|w| lower(n).contains(w))))
                .map(|a| (*a).clone())
        }
        _ => None,
    }
}

/// What a GitHub "latest release" reply means for version `current`.
pub fn evaluate(release: &Value, current: &str) -> UpdateState {
    let tag = release["tag_name"].as_str().unwrap_or_default().to_owned();
    let latest = tag.trim_start_matches(['v', 'V']).to_owned();
    let (Some(new), Some(now)) = (parse_version(&tag), parse_version(current)) else {
        return UpdateState::Failed("GitHub didn't report a release version".into());
    };
    if new <= now {
        return UpdateState::UpToDate { latest };
    }
    let assets: Vec<(String, String)> = release["assets"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| Some((x["name"].as_str()?.to_owned(), x["browser_download_url"].as_str()?.to_owned())))
                .collect()
        })
        .unwrap_or_default();
    let notes_url = release["html_url"].as_str().map(str::to_owned).unwrap_or_else(|| format!("{REPO_URL}/releases/latest"));
    let asset = pick_asset(&assets, std::env::consts::OS, std::env::consts::ARCH).map(|(name, url)| {
        let checksum = format!("{name}.sha256").to_lowercase();
        let sha256_url = assets.iter().find(|(n, _)| n.to_lowercase() == checksum).map(|(_, u)| u.clone());
        Asset { name, url, sha256_url }
    });
    UpdateState::Available { version: latest, notes_url, asset }
}

// --- installing in place ----------------------------------------------------------------

/// Whether this copy of GlideDeck can replace itself, or why not.
pub fn can_update_in_place() -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        mac::running_bundle().map(|_| ())
    }
    #[cfg(windows)]
    {
        std::env::current_exe().map(|_| ()).map_err(|e| e.to_string())
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        Err("in-place updates are for Windows and macOS".into())
    }
}

/// Downloads the release file, checks it, and stages the install.
fn prepare(asset: &Asset, version: &str, step: &dyn Fn(&str)) -> Result<InstallPlan, String> {
    can_update_in_place()?;
    let dir = std::env::temp_dir().join(format!("glidedeck-update-{version}"));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join(&asset.name);
    let part = dir.join(format!("{}.part", asset.name));
    curl(&["-sSfL", "--max-time", "900", "-o", &part.to_string_lossy(), &asset.url]).map_err(|e| format!("the download failed ({e})"))?;
    std::fs::rename(&part, &file).map_err(|e| e.to_string())?;

    step("Checking the download…");
    // The release's own checksum, when it publishes one.
    let hash_ok = match &asset.sha256_url {
        Some(url) => {
            let listed = curl(&["-sSfL", "--max-time", "30", url]).map_err(|e| format!("couldn't get the release's checksum ({e})"))?;
            let listed = parse_sha256(&String::from_utf8_lossy(&listed)).ok_or("the release's checksum file is not a SHA-256")?;
            if sha256_of(&file)? != listed {
                let _ = std::fs::remove_file(&file);
                return Err("the download doesn't match the release's checksum, so it was discarded".into());
            }
            true
        }
        None => false,
    };

    step("Getting it ready…");
    stage(&file, &dir, hash_ok)
}

/// The hex digest at the start of a `sha256sum`-style line ("<hex>  <file name>").
pub fn parse_sha256(text: &str) -> Option<String> {
    let hex = text.split_whitespace().next()?.to_lowercase();
    (hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then_some(hex)
}

/// A file's SHA-256, from the tool each system ships (`shasum`, `certutil`).
fn sha256_of(path: &std::path::Path) -> Result<String, String> {
    let p = path.to_string_lossy().into_owned();
    let out = if cfg!(windows) { run("certutil", &["-hashfile", &p, "SHA256"])? } else { run("shasum", &["-a", "256", &p])? };
    // certutil prints the digest on its own line (older versions space the bytes out).
    out.lines().filter_map(|l| parse_sha256(&l.replace(' ', ""))).next().or_else(|| parse_sha256(&out)).ok_or_else(|| "couldn't compute the download's checksum".into())
}

/// Runs a system tool and returns what it printed (stdout, then stderr).
fn run(program: &str, args: &[&str]) -> Result<String, String> {
    let mut cmd = std::process::Command::new(program);
    cmd.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let out = cmd.output().map_err(|e| format!("could not run {program}: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    if out.status.success() { Ok(text) } else { Err(text.trim().to_owned()) }
}

#[cfg(target_os = "macos")]
fn stage(dmg: &std::path::Path, dir: &std::path::Path, _hash_ok: bool) -> Result<InstallPlan, String> {
    let bundle = mac::running_bundle()?;
    let staged = mac::stage(dmg, &bundle, &dir.join("mount"))?;
    Ok(InstallPlan::MacSwap { staged, bundle })
}

#[cfg(windows)]
fn stage(msi: &std::path::Path, _dir: &std::path::Path, hash_ok: bool) -> Result<InstallPlan, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    win::verify(msi, &exe, hash_ok)?;
    Ok(InstallPlan::WindowsMsi { msi: msi.to_owned(), exe })
}

#[cfg(not(any(windows, target_os = "macos")))]
fn stage(_file: &std::path::Path, _dir: &std::path::Path, _hash_ok: bool) -> Result<InstallPlan, String> {
    Err("in-place updates are for Windows and macOS".into())
}

impl InstallPlan {
    /// Starts the helper that finishes the update once process `pid` (GlideDeck) has exited.
    pub fn install_after_exit(&self, pid: u32) -> Result<(), String> {
        match self {
            #[cfg(target_os = "macos")]
            InstallPlan::MacSwap { staged, bundle } => mac::swap_after_exit(pid, staged, bundle, true),
            #[cfg(windows)]
            InstallPlan::WindowsMsi { msi, exe } => win::install_after_exit(pid, msi, exe),
            #[allow(unreachable_patterns)]
            _ => {
                let _ = pid;
                Err("this update was prepared for another system".into())
            }
        }
    }
}

#[cfg(target_os = "macos")]
pub(crate) mod mac {
    use super::run;
    use std::path::{Path, PathBuf};

    /// The .app this process runs from, if it can be replaced where it is.
    pub fn running_bundle() -> Result<PathBuf, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let exe = exe.canonicalize().unwrap_or(exe);
        let bundle = exe.ancestors().find(|p| p.extension().is_some_and(|e| e == "app")).map(Path::to_owned).ok_or("GlideDeck isn't running from an app bundle")?;
        replaceable(&bundle)?;
        Ok(bundle)
    }

    /// An app can be replaced in place when its folder is writable and macOS isn't
    /// running it from a quarantine copy (which happens when it is opened straight
    /// from the disk image or the Downloads folder).
    pub fn replaceable(bundle: &Path) -> Result<(), String> {
        let text = bundle.to_string_lossy();
        if text.contains("/AppTranslocation/") || text.starts_with("/Volumes/") {
            return Err("GlideDeck is running from its disk image. Move it to Applications first".into());
        }
        let parent = bundle.parent().ok_or("GlideDeck's folder can't be found")?;
        let probe = parent.join(format!(".glidedeck-write-test-{}", std::process::id()));
        std::fs::write(&probe, b"").map_err(|_| format!("GlideDeck can't write to {}", parent.display()))?;
        let _ = std::fs::remove_file(&probe);
        Ok(())
    }

    /// The developer team that signed an app, if it is signed with a Developer ID.
    pub fn team_id(app: &Path) -> Option<String> {
        let out = run("codesign", &["-dv", "--verbose=4", &app.to_string_lossy()]).ok()?;
        let team = out.lines().find_map(|l| l.strip_prefix("TeamIdentifier="))?.trim();
        (!team.is_empty() && team != "not set").then(|| team.to_owned())
    }

    /// Checks that `app` is intact, signed by a developer team, and by the same team as
    /// `current` when that one is signed (a build from source is not).
    pub fn verify(app: &Path, current: &Path) -> Result<(), String> {
        run("codesign", &["--verify", "--deep", "--strict", &app.to_string_lossy()]).map_err(|e| format!("the update's signature doesn't verify ({e})"))?;
        let team = team_id(app).ok_or("the update isn't signed by its developer")?;
        if let Some(ours) = team_id(current)
            && ours != team
        {
            return Err(format!("the update is signed by a different developer ({team}, expected {ours})"));
        }
        Ok(())
    }

    /// Mounts the disk image, checks the app in it, and copies it next to `bundle` as a
    /// hidden sibling, ready to be renamed into place. Returns the copy's path.
    pub fn stage(dmg: &Path, bundle: &Path, mount: &Path) -> Result<PathBuf, String> {
        let _ = run("hdiutil", &["detach", &mount.to_string_lossy(), "-quiet", "-force"]);
        std::fs::create_dir_all(mount).map_err(|e| e.to_string())?;
        run("hdiutil", &["attach", "-nobrowse", "-readonly", "-noautoopen", "-mountpoint", &mount.to_string_lossy(), &dmg.to_string_lossy()])
            .map_err(|e| format!("the disk image couldn't be opened ({e})"))?;
        let result = (|| {
            let name = bundle.file_name().ok_or("GlideDeck's app name can't be read")?;
            let fresh = mount.join(name);
            if !fresh.is_dir() {
                return Err(format!("the disk image has no {}", name.to_string_lossy()));
            }
            verify(&fresh, bundle)?;
            let stem = bundle.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let staged = bundle.with_file_name(format!(".{stem}-update.app"));
            if staged.exists() {
                std::fs::remove_dir_all(&staged).map_err(|e| e.to_string())?;
            }
            run("ditto", &[&fresh.to_string_lossy(), &staged.to_string_lossy()]).map_err(|e| format!("the update couldn't be copied ({e})"))?;
            // The copy is what will run: check it as well.
            if let Err(e) = verify(&staged, bundle) {
                let _ = std::fs::remove_dir_all(&staged);
                return Err(e);
            }
            Ok(staged)
        })();
        let _ = run("hdiutil", &["detach", &mount.to_string_lossy(), "-quiet"]);
        result
    }

    /// Waits for `pid` to exit, moves `bundle` to the Trash, renames `staged` into its
    /// place and (with `reopen`) opens it. If the rename fails the old app is put back.
    const SWAP: &str = r#"
pid="$1"; staged="$2"; target="$3"; old="$4"; reopen="$5"
n=0
while kill -0 "$pid" 2>/dev/null; do
  n=$((n+1)); [ "$n" -gt 600 ] && exit 0
  sleep 0.2
done
[ -d "$staged" ] || exit 0
[ -n "$target" ] && [ -n "$old" ] || exit 1
mv "$target" "$old" 2>/dev/null || { old="$target.previous"; mv "$target" "$old" || exit 1; }
mv "$staged" "$target" || mv "$old" "$target"
[ "$reopen" = "1" ] && open "$target"
exit 0
"#;

    pub fn swap_after_exit(pid: u32, staged: &Path, bundle: &Path, reopen: bool) -> Result<(), String> {
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let stem = bundle.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let trash = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default().join(".Trash");
        let old = trash.join(format!("{stem} {} ({stamp}).app", super::VERSION));
        swap_after_exit_to(pid, staged, bundle, &old, reopen)
    }

    /// As [`swap_after_exit`], with the place the old app moves to.
    pub fn swap_after_exit_to(pid: u32, staged: &Path, bundle: &Path, old: &Path, reopen: bool) -> Result<(), String> {
        use std::os::unix::process::CommandExt;
        std::process::Command::new("/bin/sh")
            .args(["-c", SWAP, "glidedeck-update"])
            .arg(pid.to_string())
            .arg(staged)
            .arg(bundle)
            .arg(old)
            .arg(if reopen { "1" } else { "0" })
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .process_group(0)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

#[cfg(windows)]
mod win {
    use std::os::windows::process::CommandExt;
    use std::path::Path;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

    fn powershell(script: &str, env: &[(&str, &Path)]) -> std::process::Command {
        let mut cmd = std::process::Command::new("powershell.exe");
        cmd.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-Command", script]);
        // Paths travel as environment variables, never inside the script text.
        for (k, v) in env {
            cmd.env(k, v);
        }
        cmd
    }

    /// A file's Authenticode status and signer, as "Valid|CN=…".
    fn signature(file: &Path) -> Option<(bool, String)> {
        let out = powershell("$s = Get-AuthenticodeSignature -LiteralPath $env:GD_FILE; \"$($s.Status)|$($s.SignerCertificate.Subject)\"", &[("GD_FILE", file)])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        let (status, subject) = text.split_once('|')?;
        Some((status == "Valid", subject.to_owned()))
    }

    /// A signed GlideDeck only installs an .msi signed by the same publisher. An unsigned
    /// one (releases before code signing, or a build from source) relies on the release's
    /// checksum, and refuses a download that has neither.
    pub fn verify(msi: &Path, exe: &Path, hash_ok: bool) -> Result<(), String> {
        let new = signature(msi);
        match signature(exe) {
            Some((true, ours)) => match new {
                Some((true, theirs)) if theirs == ours => Ok(()),
                Some((true, theirs)) => Err(format!("the update is signed by a different publisher ({theirs})")),
                _ => Err("the update isn't signed, but this GlideDeck is".into()),
            },
            _ if hash_ok || matches!(new, Some((true, _))) => Ok(()),
            _ => Err("the update has no checksum and no signature to check it against".into()),
        }
    }

    /// Waits for GlideDeck to exit, upgrades with Windows Installer (a progress bar, no
    /// questions; Windows asks for permission because GlideDeck installs for all users),
    /// then starts GlideDeck again.
    const INSTALL: &str = "$p = [int]$env:GD_PID; \
Wait-Process -Id $p -Timeout 120 -ErrorAction SilentlyContinue; \
if (Get-Process -Id $p -ErrorAction SilentlyContinue) { exit 0 }; \
$i = Start-Process -FilePath msiexec.exe -ArgumentList @('/i', ('\"' + $env:GD_MSI + '\"'), '/passive', '/norestart') -Wait -PassThru; \
if (Test-Path -LiteralPath $env:GD_EXE) { Start-Process -FilePath $env:GD_EXE }";

    pub fn install_after_exit(pid: u32, msi: &Path, exe: &Path) -> Result<(), String> {
        powershell(INSTALL, &[("GD_MSI", msi), ("GD_EXE", exe)])
            .env("GD_PID", pid.to_string())
            .creation_flags(CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

/// Opens a URL or file with the system's default handler.
pub fn open_external(target: &str) {
    // Web addresses go to the URL handler directly: `cmd /C start` would
    // read `&` in a query string as a command separator.
    #[cfg(windows)]
    let result = {
        use std::os::windows::process::CommandExt;
        if glide_core::weblink::is_web_url(target) {
            std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", target.trim()]).spawn()
        } else {
            std::process::Command::new("cmd").args(["/C", "start", "", target]).creation_flags(0x0800_0000).spawn()
        }
    };
    #[cfg(target_os = "macos")]
    let result = std::process::Command::new("open").arg(target).spawn();
    #[cfg(not(any(windows, target_os = "macos")))]
    let result = std::process::Command::new("xdg-open").arg(target).spawn();
    if let Err(e) = result {
        log::warn!("could not open {target}: {e}");
    }
}

/// Shows a file in Explorer / Finder.
fn reveal(path: &std::path::Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("explorer").arg(format!("/select,{}", path.display())).creation_flags(0x0800_0000).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg("-R").arg(path).spawn();
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    if let Some(dir) = path.parent() {
        open_external(&dir.to_string_lossy());
    }
}

/// The About window, with the update check.
pub fn about_window(app: &mut GlideDeckApp, ctx: &egui::Context) {
    if !app.updater.open {
        return;
    }
    let p = theme::palette(ctx);
    let mut open = true;
    let state = app.updater.state();
    if matches!(state, UpdateState::Checking | UpdateState::Downloading { .. } | UpdateState::Preparing { .. }) {
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
    }
    let mut check = false;
    let mut download = false;
    let mut update = false;
    let mut restart = false;
    let mut install: Option<PathBuf> = None;
    egui::Window::new("About GlideDeck")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .default_width(420.0)
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                ui.label(RichText::new(icon::SPARKLE).size(40.0).color(p.accent));
                ui.label(RichText::new("GlideDeck").font(theme::semibold(24.0)));
                ui.label(RichText::new(format!("Version {VERSION}")).color(p.text_muted));
                ui.add_space(6.0);
                ui.label("Zooming presentations on an infinite canvas.\nNative, local-first and free.");
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    // Center the two buttons: measure once, then pad.
                    let w = 380.0_f32.min(ui.available_width());
                    ui.add_space(((ui.available_width() - w) / 2.0).max(0.0));
                    if ui.button(format!("{}  GlideDeck on GitHub", icon::GITHUB_LOGO)).on_hover_text(REPO_URL).clicked() {
                        open_external(REPO_URL);
                    }
                    let support = egui::Button::new(RichText::new(format!("{}  Support GlideDeck", icon::HEART)).color(p.on_accent)).fill(p.accent);
                    if ui.add(support).on_hover_text("GlideDeck is free. If it helps you, you can chip in for its development.").clicked() {
                        open_external(SUPPORT_URL);
                    }
                });
                ui.add_space(4.0);
                ui.label(RichText::new("Free and open source. If it saves you time, consider supporting it.").size(theme::SMALL).color(p.text_muted));
                ui.add_space(10.0);
            });
            ui.separator();
            ui.add_space(6.0);
            match &state {
                UpdateState::Idle => {
                    check = ui.button(format!("{}  Check for updates", icon::ARROWS_CLOCKWISE)).clicked();
                }
                UpdateState::Checking => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Checking GitHub for a newer version…");
                    });
                }
                UpdateState::UpToDate { latest } => {
                    ui.label(RichText::new(format!("{}  You're up to date (latest: {latest}).", icon::CHECK_CIRCLE)).color(p.accent));
                    check = ui.small_button("Check again").clicked();
                }
                UpdateState::Available { version, notes_url, asset } => {
                    ui.label(RichText::new(format!("{}  GlideDeck {version} is available.", icon::GIFT)).font(theme::semibold(theme::BODY)));
                    let in_place = can_update_in_place();
                    ui.horizontal(|ui| {
                        match (asset, &in_place) {
                            (Some(_), Ok(())) => {
                                update = ui
                                    .add(egui::Button::new(RichText::new(format!("{}  Update to {version}", icon::DOWNLOAD_SIMPLE)).color(p.on_accent)).fill(p.accent))
                                    .on_hover_text("Downloads the update, checks it, and installs it when GlideDeck restarts")
                                    .clicked();
                                download = ui.button("Download the installer").on_hover_text("Save the installer to Downloads and run it yourself").clicked();
                            }
                            (Some(Asset { name, .. }), Err(_)) => {
                                download = ui
                                    .add(egui::Button::new(RichText::new(format!("{}  Download {name}", icon::DOWNLOAD_SIMPLE)).color(p.on_accent)).fill(p.accent))
                                    .clicked();
                            }
                            (None, _) => {
                                ui.label(RichText::new("No installer for this system in the release.").color(p.text_muted));
                            }
                        }
                        if ui.button("What's new").clicked() {
                            open_external(notes_url);
                        }
                    });
                    if let (Some(_), Err(why)) = (asset, &in_place) {
                        ui.label(RichText::new(format!("{why}, so this update installs with the installer.")).size(theme::SMALL).color(p.text_muted));
                    }
                }
                UpdateState::Preparing { version, step } => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(format!("GlideDeck {version}: {step}"));
                    });
                }
                UpdateState::Ready { version, .. } => {
                    ui.label(RichText::new(format!("{}  GlideDeck {version} is ready.", icon::CHECK_CIRCLE)).font(theme::semibold(theme::BODY)).color(p.accent));
                    ui.horizontal(|ui| {
                        restart = ui
                            .add(egui::Button::new(RichText::new(format!("{}  Restart GlideDeck", icon::ROCKET_LAUNCH)).color(p.on_accent)).fill(p.accent))
                            .clicked();
                    });
                    ui.label(
                        RichText::new(if cfg!(target_os = "macos") {
                            "GlideDeck closes, the new version takes its place and opens. You'll be asked about unsaved work first. This version goes to the Trash."
                        } else {
                            "GlideDeck closes, Windows installs the new version and opens it. You'll be asked about unsaved work first, and Windows asks once for permission to install."
                        })
                        .size(theme::SMALL)
                        .color(p.text_muted),
                    );
                }
                UpdateState::Downloading { version, name } => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(format!("Downloading {name} (GlideDeck {version})…"));
                    });
                }
                UpdateState::Downloaded { version, path } => {
                    ui.label(RichText::new(format!("{}  GlideDeck {version} is in {}.", icon::CHECK_CIRCLE, path.parent().map(|d| d.display().to_string()).unwrap_or_default())).color(p.accent));
                    ui.horizontal(|ui| {
                        let label = if cfg!(target_os = "macos") { "Open the installer" } else { "Install now" };
                        if ui.add(egui::Button::new(RichText::new(format!("{}  {label}", icon::ROCKET_LAUNCH)).color(p.on_accent)).fill(p.accent)).clicked() {
                            install = Some(path.clone());
                        }
                        if ui.button("Show in folder").clicked() {
                            reveal(path);
                        }
                    });
                    ui.label(
                        RichText::new(if cfg!(target_os = "macos") {
                            "Drag GlideDeck to Applications to replace this version, then reopen it."
                        } else {
                            "The installer upgrades this version in place. Save your work first: GlideDeck closes when it starts."
                        })
                        .size(theme::SMALL)
                        .color(p.text_muted),
                    );
                }
                UpdateState::Failed(e) => {
                    ui.label(RichText::new(format!("{}  {e}", icon::WARNING)).color(p.danger));
                    ui.horizontal(|ui| {
                        check = ui.button("Try again").clicked();
                        if ui.button("Open the Releases page").clicked() {
                            open_external(&format!("{REPO_URL}/releases/latest"));
                        }
                    });
                }
            }
            ui.add_space(4.0);
            ui.label(RichText::new("GlideDeck only goes online when you check for updates.").size(theme::CAPTION).color(p.text_muted));
        });
    if check {
        app.updater.check(ctx);
    }
    if download {
        app.updater.download(ctx);
    }
    if update {
        app.updater.update(ctx);
    }
    if restart {
        // Closing asks about unsaved work; the update installs once the window really closes.
        app.updater.restart_when_closed();
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
    if let Some(path) = install {
        open_external(&path.to_string_lossy());
        // On Windows the installer replaces the running app: close (asking to save first).
        if cfg!(windows) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
    if !open {
        app.updater.open = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn versions_compare_and_assets_match_the_platform() {
        assert_eq!(parse_version("v0.1.6"), Some((0, 1, 6)));
        assert_eq!(parse_version("1.2"), Some((1, 2, 0)));
        assert_eq!(parse_version("v2.0.0-beta.1"), Some((2, 0, 0)));
        assert!(parse_version("v0.1.10") > parse_version("0.1.9"));
        let assets = |names: &[&str]| names.iter().map(|n| (n.to_string(), format!("https://x/{n}"))).collect::<Vec<_>>();
        let a = assets(&["GlideDeck-0.2.0-x64.msi", "GlideDeck-x64.msi", "GlideDeck-0.2.0-x64.msi.sha256", "GlideDeck-0.2.0.dmg"]);
        assert_eq!(pick_asset(&a, "windows", "x86_64").unwrap().0, "GlideDeck-0.2.0-x64.msi");
        assert_eq!(pick_asset(&a, "macos", "aarch64").unwrap().0, "GlideDeck-0.2.0.dmg");
        let b = assets(&["GlideDeck-0.2.0-arm64.dmg", "GlideDeck-0.2.0-x86_64.dmg"]);
        assert_eq!(pick_asset(&b, "macos", "x86_64").unwrap().0, "GlideDeck-0.2.0-x86_64.dmg");
        assert_eq!(pick_asset(&b, "macos", "aarch64").unwrap().0, "GlideDeck-0.2.0-arm64.dmg");
        assert_eq!(pick_asset(&a, "linux", "x86_64"), None);
    }

    #[test]
    fn a_newer_release_is_offered_with_its_installer() {
        let release = json!({
            "tag_name": "v9.0.0",
            "html_url": "https://github.com/nirlotan/GlideDeck/releases/tag/v9.0.0",
            "assets": [{ "name": "GlideDeck-9.0.0-x64.msi", "browser_download_url": "https://dl/GlideDeck-9.0.0-x64.msi" },
                       { "name": "GlideDeck-9.0.0.dmg", "browser_download_url": "https://dl/GlideDeck-9.0.0.dmg" }],
        });
        match evaluate(&release, "0.1.6") {
            UpdateState::Available { version, asset, .. } => {
                assert_eq!(version, "9.0.0");
                if cfg!(any(windows, target_os = "macos")) {
                    assert!(asset.is_some());
                }
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(evaluate(&json!({ "tag_name": "v0.1.6" }), "0.1.6"), UpdateState::UpToDate { latest: "0.1.6".into() });
        assert!(matches!(evaluate(&json!({}), "0.1.6"), UpdateState::Failed(_)));
    }

    #[test]
    fn the_release_checksum_is_found_and_read() {
        let file = |n: &str| json!({ "name": n, "browser_download_url": format!("https://dl/{n}") });
        let release = json!({
            "tag_name": "v9.0.0",
            "assets": [file("GlideDeck-9.0.0-x64.msi"), file("GlideDeck-9.0.0-x64.msi.sha256"), file("GlideDeck-x64.msi"),
                       file("GlideDeck-9.0.0.dmg"), file("GlideDeck-9.0.0.dmg.sha256")],
        });
        if cfg!(any(windows, target_os = "macos")) {
            let UpdateState::Available { asset: Some(asset), .. } = evaluate(&release, "0.2.0") else { panic!("an update is offered") };
            assert_eq!(asset.sha256_url, Some(format!("https://dl/{}.sha256", asset.name)));
        }
        // The line `shasum` and the release workflow write, and what certutil prints.
        let hex = "b3b62922ec2ee03a45f0aa7b994c473a51084d679e1bd13e71622ab7dde20921";
        assert_eq!(parse_sha256(&format!("{hex}  GlideDeck-0.1.6.dmg\n")).as_deref(), Some(hex));
        assert_eq!(parse_sha256(&hex.to_uppercase()).as_deref(), Some(hex));
        assert_eq!(parse_sha256("SHA256 hash of file:"), None);
        assert_eq!(parse_sha256("<html>Not Found</html>"), None);
    }

    /// The whole macOS install, against real files and without touching /Applications:
    ///
    /// `GLIDEDECK_UPDATE_APP=<a signed GlideDeck.app> GLIDEDECK_UPDATE_DMG=<a notarized release .dmg>
    ///  GLIDEDECK_UPDATE_BAD_DMG=<an unsigned .dmg> cargo test -p glidedeck update_installs_on_macos -- --ignored`
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "needs a signed app and release disk images; run explicitly"]
    fn update_installs_on_macos() {
        use std::path::Path;
        let var = |k: &str| std::env::var_os(k).map(PathBuf::from).unwrap_or_else(|| panic!("set {k}"));
        let (app, dmg, bad) = (var("GLIDEDECK_UPDATE_APP"), var("GLIDEDECK_UPDATE_DMG"), var("GLIDEDECK_UPDATE_BAD_DMG"));
        let dir = std::env::temp_dir().join(format!("glidedeck-update-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let bundle = dir.join("GlideDeck.app");
        run("ditto", &[&app.to_string_lossy(), &bundle.to_string_lossy()]).unwrap();
        let version = |b: &Path| run("defaults", &["read", &b.join("Contents/Info.plist").to_string_lossy(), "CFBundleShortVersionString"]).unwrap().trim().to_owned();
        let before = version(&bundle);
        mac::replaceable(&bundle).unwrap();
        assert!(mac::replaceable(Path::new("/Volumes/GlideDeck/GlideDeck.app")).is_err());

        // The download's checksum is what `shasum` says it is.
        let listed = std::fs::read_to_string(format!("{}.sha256", dmg.display())).ok().and_then(|t| parse_sha256(&t));
        if let Some(listed) = listed {
            assert_eq!(sha256_of(&dmg).unwrap(), listed);
        }

        // An unsigned build is refused, and leaves nothing behind.
        let refused = mac::stage(&bad, &bundle, &dir.join("mount")).unwrap_err();
        assert!(refused.contains("sign"), "{refused}");
        assert!(!dir.join(".GlideDeck-update.app").exists());
        assert!(!dir.join("mount/GlideDeck.app").exists(), "the disk image is unmounted again");

        // A notarized release from the same team is staged next to the app.
        let staged = mac::stage(&dmg, &bundle, &dir.join("mount")).unwrap();
        assert_eq!(staged, dir.join(".GlideDeck-update.app"));
        let after = version(&staged);
        assert_ne!(before, after, "the test needs two different versions");
        assert_eq!(version(&bundle), before, "nothing changes until GlideDeck closes");

        // While "GlideDeck" (a stand-in process) runs, the helper waits; once it exits, it swaps.
        let mut stand_in = std::process::Command::new("sleep").arg("2").spawn().unwrap();
        let old = dir.join("old.app");
        mac::swap_after_exit_to(stand_in.id(), &staged, &bundle, &old, false).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(800));
        assert_eq!(version(&bundle), before, "the helper waits for the app to exit");
        stand_in.wait().unwrap();
        for _ in 0..50 {
            if !staged.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert_eq!(version(&bundle), after, "the new version is in place");
        assert_eq!(version(&old), before, "the old version was moved aside, not deleted");
        mac::verify(&bundle, &old).unwrap();
        std::fs::remove_dir_all(&dir).ok();
    }
}
