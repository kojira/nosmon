//! One-time setup: publish the doctor's profile (kind 0, `bot: true`) and,
//! when asked, create the lab room (kind 40). Prints only public ids.

use std::time::Duration;

use anyhow::{Context, Result};
use nostr_sdk::prelude::{Client, EventBuilder, FinalizeEvent, Kind};
use serde_json::json;

use crate::secrets::Secrets;

pub struct SetupOptions {
    pub relays: Vec<String>,
    pub doctor_name: String,
    pub about: String,
    pub picture: Option<String>,
    pub lud16: Option<String>,
    /// `Some((name, about))` creates the lab room.
    pub lab: Option<(String, String)>,
}

pub fn profile_json(o: &SetupOptions) -> serde_json::Value {
    let mut v = json!({ "name": o.doctor_name, "about": o.about, "bot": true });
    if let Some(p) = &o.picture {
        v["picture"] = json!(p);
    }
    if let Some(l) = &o.lud16 {
        v["lud16"] = json!(l);
    }
    v
}

pub fn lab_json(name: &str, about: &str) -> serde_json::Value {
    json!({ "name": name, "about": about })
}

/// Returns the lab room id (hex) when one was created.
pub async fn setup(secrets: &Secrets, o: &SetupOptions) -> Result<Option<String>> {
    let client = Client::default();
    for r in &o.relays {
        client.add_relay(r.as_str()).await?;
    }
    client.connect().await;
    tokio::time::sleep(Duration::from_secs(3)).await;
    let profile = EventBuilder::new(Kind::Metadata, profile_json(o).to_string());
    let profile = profile.finalize(&secrets.doctor)?;
    let out = client
        .send_event(&profile)
        .await
        .context("profile not sent")?;
    anyhow::ensure!(!out.success.is_empty(), "no relay accepted the profile");
    let mut lab_id = None;
    if let Some((name, about)) = &o.lab {
        let room = EventBuilder::new(Kind::ChannelCreation, lab_json(name, about).to_string());
        let room = room.finalize(&secrets.doctor)?;
        let out = client
            .send_event(&room)
            .await
            .context("lab room not sent")?;
        anyhow::ensure!(!out.success.is_empty(), "no relay accepted the lab room");
        lab_id = Some(out.value.to_hex());
    }
    client.disconnect().await;
    Ok(lab_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_is_marked_as_bot() {
        let o = SetupOptions {
            relays: vec![],
            doctor_name: "doc".into(),
            about: "a".into(),
            picture: None,
            lud16: Some("doc@example.com".into()),
            lab: None,
        };
        let v = profile_json(&o);
        assert_eq!(v["bot"], true);
        assert!(v.get("picture").is_none());
        assert_eq!(v["lud16"], "doc@example.com");
        assert_eq!(lab_json("lab", "x")["name"], "lab");
    }
}
