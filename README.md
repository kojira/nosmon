# nosmon

Nostr chat-room pets. This workspace currently contains:

- `crates/nosmon-art` — deterministic creature art: genome → SVG → PNG.
- `crates/nosmon-core` — game rules (no I/O).
- `crates/nosmon-bot` — the Nostr bot (NIP-28 rooms, kind 42).
- `tools/embed-server` — local text-embedding service used for topic scoring.

## nosmon-art

All art is generated from code (no bitmap assets). The same genome, stage,
build, types and warmth always produce the same SVG.

```sh
# 100 random adults on one sheet
cargo run -p nosmon-art --release --bin sheet -- --seed 1 --stage adult --count 100 --out sheet.png
```

Other layouts: `--mode stages` (4×5 per stage), `--mode types` (12 elements ×
4 stages) and `--mode parts` (eyes, brows, mouths, ears). Add
`--lineage ostrich` for the ostrich line (larvae show the neck hint). See
`--help`.

Library entry points: `Genome::from_seed`, `render_svg(genome, stage, build,
lineage, types, warmth, hint)` and `render_png(svg, size)` (512 or 128).
`Lineage` is `Standard` or `Ostrich`; `hint` shows the ostrich sign on larvae.

Element ornaments go through `parts::ornament_plan`: each ornament takes named
slots (top, sides, back, low, ground, wrap), primary ornaments come first,
the secondary keeps one place, and each stage has a cap (egg 2, others 3).

## nosmon-bot

### Setup

1. Build and install:
   `cargo build -p nosmon-bot --release && cp target/release/nosmon-bot ~/.local/bin/`
2. Create the keys (doctor key and master seed for monster keys). The file is
   written with mode 600 and is never overwritten:
   `nosmon-bot keygen --out ~/.config/nosmon/keys`
   It prints only the file path and the doctor's public key. Back the file up; losing the master seed
   loses every monster's identity.
3. Copy `deploy/config.example.toml` to `~/.config/nosmon/config.toml` and set
   the relays, Blossom server, embedding service URL and the lab room
   (a kind 40 event id). Check it with
   `nosmon-bot check --config ~/.config/nosmon/config.toml`.
4. Start the embedding service (see `tools/embed-server/README.md`). If it is
   down, the bot falls back to keyword scoring.
5. Run `nosmon-bot run --config ~/.config/nosmon/config.toml`, or use
   `deploy/nosmon-bot.service.example` as a systemd `--user` unit.
   Logs go to stderr (`RUST_LOG` sets the level); secrets are never logged.

### Behaviour notes

- State lives in `data_dir/nosmon.sqlite3`, an append-only log the world is
  rebuilt from at start. Room speech is stored as speaker, time and topic
  points only — never message text. A backup is written daily.
- Monster state is published as addressable kind 30831 (`d` = monster id) on
  change and hourly; profiles are kind 0 with `bot: true`. Pictures (512px
  PNG) are uploaded to Blossom signed by the monster key, only when changed.
- Moderation: 5 commands per person per minute (extra ones are ignored); the
  room creator can say 「とめて」 to the doctor to stop the bot in that room;
  rooms listed in `blocklist_file` are ignored.

### Tests

`cargo test -p nosmon-bot` runs everything locally: an in-process relay,
throwaway keys, mock embedding and Blossom servers, and a fast game clock.

## License

MIT
