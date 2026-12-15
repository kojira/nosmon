# nosmon

Nostr chat-room pets. This workspace currently contains:

- `crates/nosmon-art` — deterministic creature art: genome → SVG → PNG.

## nosmon-art

All art is generated from code (no bitmap assets). The same genome, stage,
build, types and warmth always produce the same SVG.

```sh
# 100 random adults on one sheet
cargo run -p nosmon-art --release --bin sheet -- --seed 1 --stage adult --count 100 --out sheet.png
```

See `cargo run -p nosmon-art --bin sheet -- --help` for stage, type and parts sheets.

## License

MIT
