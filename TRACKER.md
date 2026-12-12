# Tracker

Compact project status. Update this file after each meaningful change.

## Now
- Phase: planning/bootstrap
- Target: ESP32-D0WD-V3 (`xtensa-esp32-none-elf`), MC Java 26.3 (protocol 777)
- MVP profile + generator skeleton done; generated Rust constants emitted.

## Done
- [x] Repo scaffolded (`oxidmine-esp`), pushed to GitHub
- [x] ESP32 board confirmed (ESP32-D0WD-V3, 4MB flash, CP210x `/dev/ttyUSB0`)
- [x] `espup`/`espflash` installed; fish env configured (`~/.config/fish/conf.d/espup.fish`)
- [x] Docs added/updated (`README.md`, `docs/hardware.md`, `docs/design.md`, `docs/finds.md`, `AGENT.md`)
- [x] MC 26.3 reports available locally in `mc_26_3/generated/reports/` (gitignored)
- [x] MVP profile TOML created (`profiles/overworld_mvp.toml`)
- [x] Generator created (`tools/gen_profile.py`) and generated minimal `src/generated/{mod,profile,blocks,packets}.rs` (numeric IDs/consts only)

## Next
- [ ] Implement `src/status.rs` (pure no_std status/ping handler using proto+generated)
- [ ] Add host-side tests for VarInt/packet framing and status ping flow
- [ ] Wire modules into build (`mod proto/status/generated`) with host-test path
- [ ] Expand generator: resolve more profile fields (biome/dimension/entities/feature-driven packet set)
- [ ] Decide minimal 26.3 config/play registry payload strategy (blobs vs structured data)
- [ ] Add generator size/count report (bytes) and deterministic output checks
- [ ] Implement minimal firmware (Wi-Fi + TCP + protocol core) using generated data
- [ ] Wire `src/proto.rs` into crate and add host-side tests for VarInt/packet framing

## Decisions
- RAM is bottleneck; flash has 4MB total (shared) -> bake only selected compact profile data.
- Do not bake all MC data; use profile manifest + Python resolver/codegen.
- Core = hand-written protocol/runtime; profile data = generated.
- `mc_26_3/` JSON reports are source-of-truth inputs, not ESP32 runtime files.
- TOML profile is enough as the initial selection/contract format.
- Using Horizon (offline forked) compatibility target: no Mojang/MSA auth, no online-mode session/encryption; keep login minimal.
- Generated firmware data stays minimal: numeric IDs/consts only; no debug name/metadata strings (except MOTD).
- Milestone 1 locked to status ping only (offline).

## Notes
- Keep entries short. Move old detail into docs/commits when needed.
