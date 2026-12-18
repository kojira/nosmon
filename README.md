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
4 stages), `--mode parts` (eyes, brows, mouths, ears) and `--mode actions`
(eating each food, a snack and each play for a few creatures). Add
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
   To publish the doctor's profile and create the lab room (kind 40), run
   `nosmon-bot setup --config ~/.config/nosmon/config.toml --create-lab <name>`
   and put the printed room id into `lab_room`. Without `--create-lab` it only
   republishes the profile.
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
- Portraits (optional): with `NOSMON_PORTRAIT_CMD` set to the codex CLI
  (for example `~/.local/share/mise/installs/node/latest/bin/codex`), each
  hatching, growing up and becoming an elder makes one generated portrait of
  that stage from the drawing (`codex exec … -i in.png`, stdin closed, 10
  minutes at most, one at a time; a failure waits 30 minutes, 3 failures
  give up). Monsters without one get theirs one by one after start, without
  a post. Pictures (profile, care, status card, dex) then show the portrait
  with the props around it; until then, or without the variable, the
  drawing is used. `NOSMON_PORTRAIT_MODEL` sets `-m`,
  `NOSMON_PORTRAIT_DIR` the parent of the work folders (default: temp),
  `NOSMON_PORTRAIT_SANDBOX` codex's `--sandbox` (default `workspace-write`).
  Portraits are logged and kept in `data_dir/portraits/<sha256>.png`;
  missing files are downloaded again from their Blossom URL at start.
- Times are receipt times. There is no account-age rule: anyone may seed,
  name, warm or vote, as long as the speech rules below hold. Messages whose
  `created_at` is more than 10 minutes off the receipt time count for
  nothing. "Spoke before"
  (liveliness) means before the current 30-minute window. "Spoke here in
  the last 7 days" (pickup, sendhome, lab pickup and adoption) never counts
  the command message itself.
- Normal stop (SIGTERM / Ctrl-C) logs every monster's state and the stop
  time; at the next start every timer and naming deadline moves later by
  the downtime. Messages are scored for topics on a separate thread (first
  500 characters, keyword fallback when the queue is full); a failed picture
  upload is not retried for 30 minutes.
- State events also go to the rooms' relay hints and `state_relays`. A room
  relay hint is kept only when it is `wss://` on a public host name (no IP
  literal, localhost, `.local` or `.internal`); at most 3 per room and
  `relay_hints_max` (default 32) in total, after which no more are added.
- Seeding by zap (`seed_zap_sats`, default 21): 「たねまき」 gets a reply
  asking for a zap to that reply; a zap receipt (kind 9735) for it starts
  the naming, with the zapper as the seeder. The receipt must be signed by
  the `nostrPubkey` of `doctor_lud16`'s LNURL endpoint (fetched once at
  start), name the doctor and the ask, and both the signed zap request and
  the invoice must carry at least the set amount. An ask is valid for a
  day and starts at most one seeding. The bot never holds funds; zaps go
  to `doctor_lud16`. Without the endpoint the bot refuses seeding (a
  warning is logged); `seed_zap_sats = 0` returns to the speech rule.
- Dex (図鑑): 18 species in growth order (the egg, two larvae, and four
  standard builds plus the ostrich line as adults, elders and venerable
  elders); names, descriptions and hints are in
  `crates/nosmon-core/data/dex.toml`. Say to the doctor:
  - 「ずかん」: everyone's dex — progress (n/18), each found species with
    the first monster to become it, its room name when known and the date,
    and one hint for a species nobody has found yet.
  - 「ずかん へや」 (`room`, `here`): species reached by monsters whose
    home is this room.
  - 「ずかん わたし」 (`me`, `mine`): species reached by monsters you had
    cared for before they reached them.
  - 「ずかん 3」 or 「ずかん ちからもち」: one species in detail (from
    everyone's dex), with its picture or its silhouette.
  Each list comes with a 768px page picture: one cell per species, found
  ones showing the monster as it looked then, missing ones a silhouette
  and "?". A page is uploaded (signed by the doctor) only when its
  contents change; the reply waits for it up to 15 seconds. When a
  species is found for the first time, the doctor says so in that room
  right after the evolution post.
- Moderation: 5 commands per person per minute (extra ones are ignored); the
  room creator can say 「とめて」 to the doctor to stop the bot in that room;
  rooms listed in `blocklist_file` are ignored.

### Operational notes (known weaknesses)

- Bootstrap: during the first `bootstrap_days` days, the first history
  import of a room in `bootstrap_rooms` (default: the lab; not limited to the
  last 7 days, up to 500 messages) keeps past speech at its `created_at`
  (a failed history fetch does not count as the first import; the next try
  still is). These rooms are watched from the start.
- No account-age rule: new accounts can name and vote. Several throwaway
  accounts that chat in a room can help vote, and can add name candidates
  (one each); the draw still picks among all of them.
- Naming is open for 10 minutes; anyone can say 「しめきり」 to close it
  early. A single name hatches at once. Otherwise the draw uses R, the hash
  of the ids of the messages received in the minute after the deadline. If only one
  person speaks in that window, they can regenerate their message (new id)
  until the draw picks the name they want. Room posts stay plain (no hashes
  or ids); H, R and the window ids are kept in the bot log for checking.
- Room voice: the nosmon posts about itself from its own key, from the egg on.
  Its own words come first in 「」 (an egg only 「………。」, a larva only cries,
  adults talk in a way that follows their main type), then plain narration of
  what happened. The new picture comes with hatching, growing up and colour
  changes. The profile (kind 0) describes the current stage and type.
- Care words work without a mention: a message that is only 「あたためる」,
  「ごはん りんご」 and so on goes to the room's nosmon (also when said to the
  doctor). Everyone who chats counts toward liveliness, new speakers too.
- An egg hatches after 48h; each warming takes 2h off, down to 24h. That
  time is divided by the number of people who warmed (up to 10): five people
  hatch it five times sooner.
- 「あそぶ」 picks a kind of play at random (from the message id, so a
  replay picks the same); 「あそぶ どろあそび」 names one: おいかけっこ (tag),
  ボールあそび (ball), どろあそび (mud), みずあそび (water), かくれんぼ
  (hide), たこあげ (kite). Each changes the status and stats its own way
  (`crates/nosmon-core/data/plays.toml`); an unknown word plays a random one
  and the reply says so. Eating and snacks make the nosmon a little dirty,
  playing more (mud the most).
- Every reply of a nosmon to a command ends with a picture of it (512px
  PNG, NIP-92 `imeta` tag): eating a food, a snack, each play, the bath (in
  a tub with foam in front), the egg warmed under a quilt, the toilet (a
  potty and sparkles), resting on a cushion for any refused care, a
  backpack by a house door for 「おむかえ」 and 「おかえり」 (also on the
  "back home" post in the room where it was asked), waving with question
  marks for help and unknown words, and for 「すてーたす」 a card with the
  status bars (rounded to steps of 20; an egg shows its warmth). Only
  "not in this room" has none. Props follow the body's size and shape. Each
  look and picture is uploaded once and its URL reused; when the upload
  fails or takes too long the reply goes out without it.
- Care needs no lively room, only the waiting times, so someone alone can
  raise a nosmon (how lively the room is still shapes growth). Replies are signed at least one second after the
  message they answer, so clients that sort by `created_at` show them below it.

### Tests

`cargo test -p nosmon-bot` runs everything locally: an in-process relay,
throwaway keys, mock embedding and Blossom servers, and a fast game clock.

## License

MIT
