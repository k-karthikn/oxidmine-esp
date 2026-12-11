# Tracker

Compact project status. Update this file after each meaningful change.

## Now
- Phase: planning/bootstrap
- Target: ESP32-D0WD-V3 (`xtensa-esp32-none-elf`), MC Java 26.3 (protocol 777)
- MVP profile draft created: `profiles/overworld_mvp.toml`

## Done
- [x] Repo scaffolded (`oxidmine-esp`), pushed to GitHub
- [x] ESP32 board confirmed (ESP32-D0WD-V3, 4MB flash, CP210x `/dev/ttyUSB0`)
- [x] `espup`/`espflash` installed; fish env configured (`~/.config/fish/conf.d/espup.fish`)
- [x] Docs added/updated (`README.md`, `docs/hardware.md`, `docs/design.md`, `docs/finds.md`, `AGENT.md`)
- [x] MC 26.3 reports available locally in `mc_26_3/generated/reports/`
- [x] MVP profile TOML created (`profiles/overworld_mvp.toml`)

## Next
- [ ] Define final profile schema (confirm fields/values)
- [ ] Create `tools/gen_profile.py` (read profile + mc_26_3 reports -> emit `src/generated/`)
- [ ] Decide minimal 26.3 packet/registry set for MVP (status/login/config/play)
- [ ] Generate compact Rust const/static data for MVP profile
- [ ] Implement minimal firmware (Wi-Fi + TCP + protocol core)

## Decisions
- RAM is bottleneck; flash has 4MB total (shared) -> bake only selected compact profile data.
- Do not bake all MC data; use profile manifest + Python resolver/codegen.
- Core = hand-written protocol/runtime; profile data = generated.
- `mc_26_3/` JSON reports are source-of-truth inputs, not ESP32 runtime files.

## Notes
- Keep entries short. Move old detail into docs/commits when needed.
