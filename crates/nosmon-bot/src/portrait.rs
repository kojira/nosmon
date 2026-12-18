//! Making a portrait with an external image generator (the codex CLI):
//! the drawing goes in as `in.png` in a fresh work folder, the generator
//! writes `out.png`, which is cleaned with [`nosmon_art::clean_portrait`].
//! Off unless `NOSMON_PORTRAIT_CMD` is set.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};

/// The generator gets at most this long per portrait.
pub const PORTRAIT_TIMEOUT: Duration = Duration::from_secs(10 * 60);

/// What the generator is asked to do with the drawing.
/// Bumped when [`PORTRAIT_PROMPT`] changes so older portraits are made again.
pub const PORTRAIT_STYLE: u32 = 3;

pub const PORTRAIT_PROMPT: &str = "添付の絵は自作の育成ゲームのモンスターの設計図です。これを元に、日本のマスコットキャラクター（サンリオやちいかわ、たまごっちのような）として、思いきりかわいくデザインし直した絵を画像生成で 1 枚作ってください。体の形・耳や角・目の種類・手足・しっぽ・羽・持ち物・属性の飾り（炎など）といった特徴とその配置は残す。変えてよいもの：頭身、目（大きく、きらきら）、口（小さく）、色（元の色に近いやわらかいパステル、くすみなし）、線（細めでやさしい茶色系）。眉はうすいやわらかい弧にするか描かない（一文字のつながった眉やしかめ顔にしない）。星やハートの目にも中に瞳と光を入れて、こちらを見つめるやさしい表情にする。ほっぺは丸いピンクだけにする（うずまきや四角い飾りは描かない）。表情は笑顔かおだやかな顔。手は丸いミトンのような形にして、爪・はさみ・指先のとがったものは描かない（ロボットの腕も先は丸い手にする）。背景は完全に白一色（#FFFFFF）で影なし、正面向き全身、文字なし、1 体だけ、まわりに余白をとる。生成した画像をこのフォルダに out.png として保存してください。";

/// How to run the generator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortraitConfig {
    /// The codex executable.
    pub cmd: PathBuf,
    /// `-m` for codex; its own default when unset.
    pub model: Option<String>,
    /// Work folders are made under this.
    pub work_dir: PathBuf,
    /// `--sandbox` for codex.
    pub sandbox: String,
}

impl PortraitConfig {
    /// From `NOSMON_PORTRAIT_CMD` (required), `NOSMON_PORTRAIT_MODEL`,
    /// `NOSMON_PORTRAIT_DIR` (default: the system temp folder) and
    /// `NOSMON_PORTRAIT_SANDBOX` (default "workspace-write").
    pub fn from_env() -> Option<Self> {
        let var = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
        Self::from_vars(var)
    }

    /// Like [`PortraitConfig::from_env`] with `var` looking up a variable.
    pub fn from_vars(var: impl Fn(&str) -> Option<String>) -> Option<Self> {
        Some(PortraitConfig {
            cmd: PathBuf::from(var("NOSMON_PORTRAIT_CMD")?),
            model: var("NOSMON_PORTRAIT_MODEL"),
            work_dir: var("NOSMON_PORTRAIT_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir),
            sandbox: var("NOSMON_PORTRAIT_SANDBOX").unwrap_or_else(|| "workspace-write".into()),
        })
    }
}

/// The configured maker, or `None` (portraits off) without
/// `NOSMON_PORTRAIT_CMD`.
pub fn maker_from_env() -> Option<std::sync::Arc<dyn PortraitMaker>> {
    let Some(c) = PortraitConfig::from_env() else {
        tracing::info!("NOSMON_PORTRAIT_CMD is not set: portraits are off");
        return None;
    };
    tracing::info!(cmd = %c.cmd.display(), model = ?c.model, "portraits are on");
    Some(std::sync::Arc::new(CodexMaker::new(c)))
}

/// Turns a drawing (PNG) into a cleaned portrait PNG.
pub trait PortraitMaker: Send + Sync {
    fn make(&self, drawing: &[u8]) -> Result<Vec<u8>>;
}

/// Runs codex as configured.
pub struct CodexMaker {
    pub config: PortraitConfig,
    pub timeout: Duration,
}

impl CodexMaker {
    pub fn new(config: PortraitConfig) -> Self {
        CodexMaker {
            config,
            timeout: PORTRAIT_TIMEOUT,
        }
    }

    fn command(&self, dir: &Path) -> Command {
        let c = &self.config;
        let mut cmd = Command::new(&c.cmd);
        cmd.args(["exec", "--skip-git-repo-check", "--sandbox", &c.sandbox]);
        if let Some(m) = &c.model {
            cmd.args(["-m", m]);
        }
        cmd.args(["-i", "in.png", "--", PORTRAIT_PROMPT]);
        // codex.js starts with `env node`: node sits next to it (mise).
        if let Some(bin) = c.cmd.parent().filter(|p| !p.as_os_str().is_empty()) {
            let path = std::env::var_os("PATH").unwrap_or_default();
            let mut dirs = vec![bin.to_path_buf()];
            dirs.extend(std::env::split_paths(&path));
            if let Ok(joined) = std::env::join_paths(dirs) {
                cmd.env("PATH", joined);
            }
        }
        cmd.current_dir(dir).stdin(Stdio::null());
        cmd
    }

    fn run_in(&self, dir: &Path, drawing: &[u8]) -> Result<Vec<u8>> {
        std::fs::write(dir.join("in.png"), drawing)?;
        let log = std::fs::File::create(dir.join("log.txt"))?;
        let mut child = self
            .command(dir)
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()
            .with_context(|| format!("cannot start {}", self.config.cmd.display()))?;
        let start = Instant::now();
        let status = loop {
            if let Some(s) = child.try_wait()? {
                break s;
            }
            if start.elapsed() > self.timeout {
                let _ = child.kill();
                let _ = child.wait();
                bail!("generator timed out after {:?}", self.timeout);
            }
            std::thread::sleep(Duration::from_millis(500));
        };
        let out = std::fs::read(dir.join("out.png"))
            .with_context(|| format!("no out.png (generator exit: {status})"))?;
        Ok(nosmon_art::clean_portrait(&out)?)
    }
}

impl PortraitMaker for CodexMaker {
    fn make(&self, drawing: &[u8]) -> Result<Vec<u8>> {
        std::fs::create_dir_all(&self.config.work_dir)?;
        let dir = work_folder(&self.config.work_dir)?;
        let made = self.run_in(&dir, drawing);
        let _ = std::fs::remove_dir_all(&dir);
        made
    }
}

/// A new empty folder under `root`.
fn work_folder(root: &Path) -> Result<PathBuf> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = root.join(format!("nosmon-portrait-{}-{nanos}", std::process::id()));
    std::fs::create_dir(&dir)?;
    Ok(dir)
}

/// Where portrait `sha256` is kept: `<data_dir>/portraits/<sha256>.png`.
pub fn portrait_path(data_dir: &Path, sha256: &str) -> PathBuf {
    data_dir.join("portraits").join(format!("{sha256}.png"))
}

/// Downloads portrait `sha256` from `url` into its place under `data_dir`
/// (restoring the files after a backup was restored).
pub fn fetch_portrait(data_dir: &Path, sha256: &str, url: &str) -> Result<()> {
    let png = ureq::get(url)
        .call()
        .context("portrait download failed")?
        .body_mut()
        .read_to_vec()?;
    anyhow::ensure!(
        crate::blossom::sha256_hex(&png) == sha256,
        "downloaded portrait has another hash"
    );
    let path = portrait_path(data_dir, sha256);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, png)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_command_portraits_are_off() {
        assert_eq!(PortraitConfig::from_vars(|_| None), None);
        let c = PortraitConfig::from_vars(|k| {
            (k == "NOSMON_PORTRAIT_CMD").then(|| "/bin/codex".to_owned())
        })
        .unwrap();
        assert_eq!(c.cmd, PathBuf::from("/bin/codex"));
        assert_eq!(c.model, None);
        assert_eq!(c.sandbox, "workspace-write");
    }

    #[cfg(unix)]
    #[test]
    fn a_generator_without_out_png_or_too_slow_fails() {
        let root = tempfile::tempdir().unwrap();
        let config = |cmd: &str| PortraitConfig {
            cmd: PathBuf::from(cmd),
            model: None,
            work_dir: root.path().to_path_buf(),
            sandbox: "workspace-write".into(),
        };
        let quiet = CodexMaker::new(config("/usr/bin/true"));
        let e = quiet.make(b"png").unwrap_err();
        assert!(format!("{e:#}").contains("no out.png"), "{e:#}");
        let script = root.path().join("slow.sh");
        std::fs::write(&script, "#!/bin/sh\nsleep 5\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let slow = CodexMaker {
            config: config(script.to_str().unwrap()),
            timeout: Duration::from_millis(300),
        };
        let e = slow.make(b"png").unwrap_err();
        assert!(format!("{e:#}").contains("timed out"), "{e:#}");
        // work folders are removed
        let left: Vec<_> = std::fs::read_dir(root.path())
            .unwrap()
            .flatten()
            .filter(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with("nosmon-portrait-")
            })
            .collect();
        assert!(left.is_empty());
    }
}
