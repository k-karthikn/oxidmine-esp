# AGENT.md — oxidmine-esp

## Project

- **Name:** `oxidmine-esp` (bare-metal, `no_std` Minecraft server for ESP32 in Rust)
- **Repo:** https://github.com/k-karthikn/oxidmine-esp
- **Status:** scaffold/bootstrap only. No gameplay/protocol implementation yet; keep changes minimal and intentional.

## Confirmed hardware

- **Board MCU:** ESP32-D0WD-V3 (rev v3.1), Xtensa LX6 dual-core + LP core, 240 MHz
- **Flash:** 4 MB (reported)
- **USB-UART:** Silicon Labs CP210x (`10c4:ea60`), typically `/dev/ttyUSB0`
- **Default target:** `xtensa-esp32-none-elf` (configured in `.cargo/config.toml`)
- Details: [`docs/hardware.md`](docs/hardware.md)

## Toolchain & commands

Requires the Espressif Rust toolchain (`espup`) and `espflash`.

```sh
# load ESP toolchain env (each new shell)
. $HOME/export-esp.sh          # bash/zsh
# fish: source ~/.config/fish/conf.d/espup.fish (if configured)

# build (from project root)
cargo build --release

# flash + monitor (from project root; runner configured in .cargo/config.toml)
cargo run --release
```

Notes:
- Run cargo/espflash commands from the project root: `/home/karthi/Projects/oxidmine-esp`.
- Serial access needs the user in `uucp` (or `dialout`) group; otherwise use `sudo` for flashing.
- Do not start a second `espup install` while one is running.

## Design constraints (non-negotiable)

- **`no_std` bare metal.** Prefer `esp-hal` + `embassy` + `embassy-net`; avoid FreeRTOS.
- **RAM-first:** ESP32 SRAM is tight (~320 KB usable range, depends on config). Avoid heap churn.
- **Zero-allocation hot path:** use static/fixed buffers (`heapless` or raw slices) for packet parse/serialize.
- **No chunk storage in RAM:** generate chunk/block data on-the-fly (seeded PRNG/fast math), send, drop.
- **Flash-baked data:** keep registries/dimension/minimal protocol data as `const`/`.rodata` where possible.
- **Minimal scope first:** Handshake, Status Ping (MOTD), Login, Play keep-alive, player position updates, small view distance (2–3 chunks). No mobs/redstone initially.

## Protocol reference

- Local MC reference notes: [`docs/finds.md`](docs/finds.md) (MC 26.3, protocol 777, world 5023, Java 25, generated report paths).
- Lock the actual target protocol/version before implementing protocol logic.

## Repo conventions

- Keep the structure simple and consistent with the existing scaffold.
- No secrets in git: `.env` is ignored; use `.env.example`.
- Prefer host-side tests for pure logic (protocol encoding/decoding, PRNG, chunk math) under `tests/`.
- Update docs when hardware/protocol/tooling decisions change.
- This repo is early-stage; avoid adding heavy dependencies or speculative modules without a clear need.

## Architecture diagrams (required)

- **Every time a component/module/function/file is added or changed in a way that affects behavior or structure, update the diagrams.**
- Use **D2** (`docs/diagrams/*.d2`) and render SVG (`d2 --layout=elk <name>.d2 <name>.svg`).
- Main big-picture diagram: `docs/diagrams/architecture.d2` (+ `.svg`). Keep it current.
- Each diagram must show the **big picture**: components, connections, flow direction, data in, data out, and data movement. When adding a new component/function/file, show where it fits and what it receives/returns/passes on.
- Add a focused diagram when a flow is complex, but do not leave the main architecture diagram stale.

## Tracker & commits (required)

- Keep `TRACKER.md` updated after each meaningful change (what changed, what's next, decisions). Keep it compact.
- Before ending a work session with file changes, make a git commit with a clear message.
- After committing, update `TRACKER.md` if the status/next steps changed, then commit that tracker update too (or include it in the same commit).
