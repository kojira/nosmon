//! `nosmon-bot run|check --config <file>` or `nosmon-bot keygen --out <dir>`.

use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use nosmon_bot::config::Config;
use nosmon_bot::secrets::Secrets;

const USAGE: &str = "usage:
  nosmon-bot run --config <config.toml>
  nosmon-bot check --config <config.toml>
  nosmon-bot keygen --out <dir>
  nosmon-bot setup --config <config.toml> [--create-lab <name>]";

fn flag(args: &[String], name: &str) -> Option<PathBuf> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from)
}

fn main() -> Result<()> {
    // Both rustls backends are linked (nostr-sdk and ureq); pick one for wss.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("keygen") => {
            let dir = flag(&args, "--out").context(USAGE)?;
            let secrets = Secrets::generate();
            let path = secrets.write_new(&dir)?;
            println!("wrote {} (mode 600)", path.display());
            println!("doctor pubkey: {}", secrets.doctor.public_key().to_hex());
            Ok(())
        }
        Some("run") => {
            let path = flag(&args, "--config").context(USAGE)?;
            let config = Config::load(&path)?;
            init_logging();
            let secrets = Secrets::load(&config.key_file)?;
            let rt = tokio::runtime::Runtime::new()?;
            rt.block_on(nosmon_bot::run::run(config, secrets))
        }
        Some("setup") => {
            let path = flag(&args, "--config").context(USAGE)?;
            let config = Config::load_unchecked(&path)?;
            init_logging();
            let secrets = Secrets::load(&config.key_file)?;
            let lab = args
                .iter()
                .position(|a| a == "--create-lab")
                .and_then(|i| args.get(i + 1))
                .map(|name| {
                    (
                        name.clone(),
                        nosmon_bot::texts::lab_about(&config.doctor_name),
                    )
                });
            let options = nosmon_bot::setup::SetupOptions {
                relays: config.relays.clone(),
                doctor_name: config.doctor_name.clone(),
                about: nosmon_bot::texts::doctor_about(),
                picture: Some(upload_doctor_picture(&config, &secrets)?),
                lud16: config.doctor_lud16.clone(),
                lab,
            };
            let rt = tokio::runtime::Runtime::new()?;
            let lab_id = rt.block_on(nosmon_bot::setup::setup(&secrets, &options))?;
            println!(
                "doctor profile published: {}",
                secrets.doctor.public_key().to_hex()
            );
            if let Some(id) = lab_id {
                println!("lab room created: {id}");
            }
            Ok(())
        }
        Some("check") => {
            let path = flag(&args, "--config").context(USAGE)?;
            let config = Config::load(&path)?;
            init_logging();
            let secrets = Secrets::load(&config.key_file)?;
            tracing::info!(doctor = %secrets.doctor.public_key(), "config and keys ok");
            Ok(())
        }
        _ => bail!("{USAGE}"),
    }
}

fn init_logging() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

/// Uploads the doctor's portrait (512px PNG) and returns its URL.
fn upload_doctor_picture(config: &Config, secrets: &Secrets) -> Result<String> {
    let png = nosmon_art::png::render_png(&nosmon_art::doctor::doctor_svg(), 512)?;
    let client = nosmon_bot::blossom::BlossomClient::new(&config.blossom_url);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs();
    Ok(client.upload_png(&secrets.doctor, &png, now)?.url)
}
