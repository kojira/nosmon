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

## License

MIT
