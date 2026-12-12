# Tracker

Compact project state for agents/humans. Update this after meaningful changes.

## Now
- Phase: MVP milestone 1 (status ping only, offline/Horizon-compatible)
- Target: ESP32-D0WD-V3 (`xtensa-esp32-none-elf`), MC Java 26.3 (protocol 777)
- Pure `no_std` status handler + host tests passing; ESP32 TCP wiring next.

## Done
- [x] Repo scaffolded (`oxidmine-esp`), pushed to GitHub
- [x] ESP32 board confirmed (ESP32-D0WD-V3, 4MB flash, CP210x `/dev/ttyUSB0`)
- [x] `espup`/`espflash` installed; fish env configured (`~/.config/fish/conf.d/espup.fish`)
- [x] Docs added/updated (`README.md`, `docs/hardware.md`, `docs/design.md`, `docs/finds.md`, `AGENT.md`)
- [x] MC 26.3 reports available locally in `mc_26_3/generated/reports/` (gitignored)
- [x] MVP profile TOML created (`profiles/overworld_mvp.toml`)
- [x] Generator created (`tools/gen_profile.py`) and generated minimal `src/generated/{mod,profile,blocks,packets}.rs` (numeric IDs/consts only)
- [x] Milestone 1 locked to status ping only (`docs/protocol-mvp.md`)
- [x] Generator narrowed by feature flags (status profile emits 5 packet IDs)
- [x] Pure `no_std` status handler implemented (`src/status.rs`) with proto helpers (`src/proto.rs`)
- [x] Host-side tests added and passing (`tests/host.rs`, x86_64 host target)
- [x] Architecture diagram rule added to `AGENT.md`; simple current-code D2 diagram created (`docs/diagrams/architecture.*`)

## Next
- [ ] Wire status handler into real ESP32 TCP loop (`esp-hal` + `embassy-net`) for milestone 1
- [ ] Add milestone 2 scope (offline login/config/play) after status ping works on hardware
- [ ] Expand generator for milestone 2 (feature-driven packet set / profile fields)
- [ ] Decide minimal 26.3 config/play registry payload strategy (blobs vs structured data)
- [ ] Add generator size/count report (bytes) and deterministic output checks

## Decisions
- No baking all MC data: use selected profile manifest -> generate minimal Rust `const/static` data.
- Keep firmware core hand-written; generated data is only IDs/metadata needed by the profile.
- Offline/Horizon-compatible target: no Mojang/MSA auth, no online-mode session/encryption; keep login minimal.
- Generated firmware data stays minimal: numeric IDs/consts only; no debug name/metadata strings (except MOTD).
- Milestone 1 locked to status ping only (offline), with fixed small buffers and max packet 1024 bytes.
- Every new component/function/file change must be reflected in a simple D2 diagram (current files/functions/imports/data flow).

## Notes / Blockers
- `src/main.rs` is still a scaffold; real ESP32 entrypoint/Wi-Fi/TCP not wired yet.
- `src/handler.rs` is empty/unused (can be removed or repurposed later).
- Host tests run with: `cargo +stable test --test host --target x86_64-unknown-linux-gnu` (esp toolchain cross-libs make default test awkward).
