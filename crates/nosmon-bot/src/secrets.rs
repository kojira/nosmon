//! The key file: the doctor's nsec and the master seed for nosmon keys.
//! Values are never printed; `Debug` is redacted and errors carry no secrets.

use std::fmt;
use std::io::Write;
use std::path::Path;

use anyhow::{bail, Context, Result};
use nostr_sdk::prelude::{FromBech32, Keys, SecretKey, ToBech32};
use serde::Deserialize;
use zeroize::Zeroize;

pub const KEY_FILE_NAME: &str = "keys.toml";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KeyFile {
    doctor_nsec: String,
    /// 32 bytes, hex.
    master_seed: String,
}

/// Loaded secrets. The master seed is wiped from memory on drop.
pub struct Secrets {
    pub doctor: Keys,
    pub master_seed: [u8; 32],
}

impl fmt::Debug for Secrets {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Secrets")
            .field("doctor", &self.doctor.public_key())
            .field("master_seed", &"<redacted>")
            .finish()
    }
}

impl Drop for Secrets {
    fn drop(&mut self) {
        self.master_seed.zeroize();
    }
}

impl Drop for KeyFile {
    fn drop(&mut self) {
        self.doctor_nsec.zeroize();
        self.master_seed.zeroize();
    }
}

impl Secrets {
    pub fn parse(text: &str) -> Result<Self> {
        // toml errors may quote the offending line; drop the detail.
        let f: KeyFile = toml::from_str(text).map_err(|_| anyhow::anyhow!("invalid key file"))?;
        let sk = SecretKey::from_bech32(&f.doctor_nsec)
            .map_err(|_| anyhow::anyhow!("key file: doctor_nsec is not a valid nsec"))?;
        let mut master_seed = [0u8; 32];
        let decoded = hex::decode_to_slice(f.master_seed.trim(), &mut master_seed);
        if decoded.is_err() {
            master_seed.zeroize();
            bail!("key file: master_seed must be 64 hex chars");
        }
        Ok(Secrets {
            doctor: Keys::new(sk),
            master_seed,
        })
    }

    /// Reads the key file, refusing it unless only the owner can read it.
    pub fn load(path: &Path) -> Result<Self> {
        check_mode(path)?;
        let mut text = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read key file {}", path.display()))?;
        let parsed = Self::parse(&text);
        text.zeroize();
        parsed
    }

    /// Fresh random keys (for `keygen` and tests).
    pub fn generate() -> Self {
        let doctor = Keys::new(SecretKey::generate());
        let mut master_seed = [0u8; 32];
        getrandom_fill(&mut master_seed);
        Secrets {
            doctor,
            master_seed,
        }
    }

    pub fn to_toml(&self) -> String {
        let nsec = self
            .doctor
            .secret_key()
            .to_bech32()
            .expect("secret key encodes");
        format!(
            "# nosmon secrets. Keep this file private (chmod 600).\n\
             doctor_nsec = \"{nsec}\"\nmaster_seed = \"{}\"\n",
            hex::encode(self.master_seed)
        )
    }

    /// Writes `<dir>/keys.toml` with mode 600. Fails if it already exists.
    pub fn write_new(&self, dir: &Path) -> Result<std::path::PathBuf> {
        std::fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
        let path = dir.join(KEY_FILE_NAME);
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut file = opts
            .open(&path)
            .with_context(|| format!("cannot create {} (exists?)", path.display()))?;
        file.write_all(self.to_toml().as_bytes())?;
        Ok(path)
    }
}

fn getrandom_fill(buf: &mut [u8]) {
    // A secp256k1 secret key is 32 uniformly random bytes from the OS RNG.
    buf.copy_from_slice(&SecretKey::generate().secret_bytes()[..buf.len()]);
}

#[cfg(unix)]
fn check_mode(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let meta =
        std::fs::metadata(path).with_context(|| format!("cannot stat {}", path.display()))?;
    let mode = meta.permissions().mode() & 0o777;
    if mode & 0o077 != 0 {
        bail!(
            "key file {} must be mode 600 (now {:o})",
            path.display(),
            mode
        );
    }
    Ok(())
}

#[cfg(not(unix))]
fn check_mode(_path: &Path) -> Result<()> {
    Ok(())
}
