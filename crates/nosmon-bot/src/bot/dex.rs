//! The dex: recording species, the doctor's "ずかん" replies and their
//! pictures (a page per view, a card per species), and the note when a new
//! species is found.

use std::collections::BTreeMap;

use anyhow::Result;
use nosmon_art::png::PngError;
use nosmon_art::DEX_PAGE;
use nosmon_core::dex::{dex_ask, dex_by_key, dex_species, month_day, DexAsk, DexSpecies, DexView};
use nosmon_core::text::species_key;
use nostr_sdk::prelude::Event;

use super::action_picture::{ActionPicture, PictureSource};
use super::picture_replies::DOCTOR_QUEUE;
use super::Bot;
use crate::art::look_key;
use crate::blossom::{sha256_hex, BlobDescriptor};
use crate::clock::wall_now;
use crate::dex_art::{dex_card_png, dex_page_png, DexPageCell};
use crate::dex_book::Reach;
use crate::dex_texts::{self, DexLine};
use crate::entry::Entry;

/// Look key part of a picture key: "-" when not found, "sample" when found
/// without a known look; with the portrait's hash when one is shown.
fn reach_key(reach: Option<&Reach>, portrait: Option<&(String, Vec<u8>)>) -> String {
    let look = match reach {
        None => return "-".into(),
        Some(r) => r.look.as_ref().map_or("sample".into(), look_key),
    };
    match portrait {
        Some((sha, _)) => format!("{look}|portrait:{sha}"),
        None => look,
    }
}

impl Bot {
    /// Logs that monster `id` became its current species, and on a first
    /// find logs the find and tells the room where it happened.
    pub(crate) fn record_species(&mut self, id: &str, first_find: bool, now: u64) -> Result<()> {
        let Some(m) = self.world.monsters.get(id).map(|e| e.monster.clone()) else {
            return Ok(());
        };
        let species = species_key(&m);
        self.record(Entry::SpeciesReached {
            monster: id.to_owned(),
            room: m.home.clone(),
            species: species.clone(),
            at: now,
            carers: m.carers.keys().cloned().collect(),
        })?;
        if !first_find {
            return Ok(());
        }
        self.record(Entry::Dex {
            species: species.clone(),
            at: now,
            monster: Some(id.to_owned()),
            room: Some(m.home.clone()),
        })?;
        let room = m.current_room();
        match dex_by_key(&species) {
            Some(s) if !self.room_blocked(room) => {
                self.doctor_post(room, &dex_texts::dex_new_species(s))
            }
            _ => Ok(()),
        }
    }

    /// "ずかん [へや|わたし|<number>|<name>]".
    pub(crate) fn dex_command(&mut self, room: &str, event: &Event, words: &str) -> Result<()> {
        let pubkey = event.pubkey.to_hex();
        let (text, source) = match dex_ask(words) {
            DexAsk::View(view) => {
                let found: BTreeMap<String, Reach> = self
                    .world
                    .dex
                    .view(view, room, &pubkey)
                    .into_iter()
                    .map(|(k, r)| (k, r.clone()))
                    .collect();
                let lines: Vec<DexLine> = dex_species()
                    .iter()
                    .filter_map(|s| found.get(&s.key).map(|r| self.dex_line(s, r)))
                    .collect();
                let roll = u64::from_be_bytes(event.id.to_bytes()[..8].try_into()?);
                let text = dex_texts::dex_page(view, &lines, roll);
                let cells: Vec<(&DexSpecies, Option<&Reach>)> = dex_species()
                    .iter()
                    .map(|s| (s, found.get(&s.key)))
                    .collect();
                (text, self.dex_page_picture(view, &cells))
            }
            DexAsk::Species(s) => {
                let first = self.world.dex.first.get(&s.key).cloned();
                let line = first.as_ref().map(|r| self.dex_line(s, r));
                let text = dex_texts::dex_species_text(s, line.as_ref());
                (text, self.dex_card_picture(s, first.as_ref()))
            }
            DexAsk::Unknown => (
                dex_texts::dex_unknown(words.trim()),
                PictureSource::Ready(None),
            ),
        };
        let keys = self.doctor.clone();
        self.reply_with_source(&keys, DOCTOR_QUEUE, room, event, &text, source)
    }

    fn dex_line<'a>(&self, s: &'a DexSpecies, r: &Reach) -> DexLine<'a> {
        let monster = r.monster.as_ref().map(|id| {
            self.world.monsters.get(id).map_or_else(
                || r.look.as_ref().map(|m| m.name.clone()),
                |e| Some(e.monster.name.clone()),
            )
        });
        let room = r
            .room
            .as_ref()
            .and_then(|room| self.db.room_name(room).ok().flatten());
        DexLine {
            species: s,
            monster: monster.flatten(),
            room,
            date: month_day(r.at),
        }
    }

    fn dex_page_picture(
        &mut self,
        view: DexView,
        cells: &[(&DexSpecies, Option<&Reach>)],
    ) -> PictureSource {
        let portraits: Vec<_> = cells
            .iter()
            .map(|(s, r)| self.reach_portrait(s, *r))
            .collect();
        let parts: Vec<String> = cells
            .iter()
            .zip(&portraits)
            .map(|((s, r), p)| format!("{}={}", s.no, reach_key(*r, p.as_ref())))
            .collect();
        let key = format!("dex:{}|{}", view.key(), parts.join(","));
        let with: Vec<DexPageCell> = cells
            .iter()
            .zip(&portraits)
            .map(|((s, r), p)| (*s, *r, p.as_ref().map(|p| p.1.as_slice())))
            .collect();
        self.dex_picture(key, || dex_page_png(&with))
    }

    fn dex_card_picture(&mut self, s: &DexSpecies, first: Option<&Reach>) -> PictureSource {
        let portrait = self.reach_portrait(s, first);
        let key = format!("dex:card|{}={}", s.no, reach_key(first, portrait.as_ref()));
        let png = portrait.as_ref().map(|p| p.1.as_slice());
        self.dex_picture(key, || dex_card_png(s, first, png))
    }

    /// The portrait of the monster that reached species `s` in `r`, at the
    /// species' stage.
    fn reach_portrait(&self, s: &DexSpecies, r: Option<&Reach>) -> Option<(String, Vec<u8>)> {
        let id = r?.monster.as_ref()?;
        self.stage_portrait(id, s.form().stage)
    }

    /// A logged dex picture for `key` (or for the same PNG), else the PNG
    /// to upload.
    fn dex_picture<F>(&mut self, key: String, render: F) -> PictureSource
    where
        F: FnOnce() -> Result<Vec<u8>, PngError>,
    {
        if let Some((sha256, url)) = self.world.dex_pictures.get(&key) {
            return PictureSource::Ready(Some(dex_picture(url, sha256)));
        }
        if self.action_upload_retry.waiting(DOCTOR_QUEUE, wall_now()) {
            return PictureSource::Ready(None);
        }
        let png = match render() {
            Ok(p) => p,
            Err(e) => {
                tracing::warn!("dex picture: {e:#}");
                return PictureSource::Ready(None);
            }
        };
        let sha256 = sha256_hex(&png);
        let same = self.world.dex_pictures.values().find(|(s, _)| *s == sha256);
        if let Some((_, url)) = same.cloned() {
            if let Err(e) = self.log_dex_picture(key, &sha256, &url) {
                tracing::warn!("dex picture: {e:#}");
            }
            return PictureSource::Ready(Some(dex_picture(&url, &sha256)));
        }
        PictureSource::Upload { key, png }
    }

    /// Logs a finished dex upload under `key`, or notes the failure.
    pub(crate) fn uploaded_dex_picture(
        &mut self,
        key: String,
        uploaded: Result<BlobDescriptor>,
    ) -> Option<ActionPicture> {
        match uploaded {
            Ok(desc) => {
                if let Err(e) = self.log_dex_picture(key, &desc.sha256, &desc.url) {
                    tracing::warn!("dex picture: {e:#}");
                    return None;
                }
                Some(dex_picture(&desc.url, &desc.sha256))
            }
            Err(e) => {
                tracing::warn!("dex picture upload failed: {e:#}");
                self.action_upload_retry.failed(DOCTOR_QUEUE, wall_now());
                None
            }
        }
    }

    fn log_dex_picture(&mut self, key: String, sha256: &str, url: &str) -> Result<()> {
        self.record(Entry::DexPicture {
            key,
            sha256: sha256.to_owned(),
            url: url.to_owned(),
        })
    }
}

fn dex_picture(url: &str, sha256: &str) -> ActionPicture {
    ActionPicture {
        url: url.to_owned(),
        sha256: sha256.to_owned(),
        size: DEX_PAGE,
    }
}
