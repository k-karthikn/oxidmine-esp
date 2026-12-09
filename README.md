# oxidmine-esp

A bare-metal, `no_std` Minecraft server for ESP32, written in Rust.

> Status: **bootstrap / scaffold only** — no implementation code yet.

## Goal

Run a lightweight, custom Minecraft server (inspired by Horizon / bareiron)
directly on an ESP32 microcontroller using bare-metal Rust (`no_std`).

## Target hardware

- **Chip (tentative):** ESP32 (Xtensa LX6, dual-core, ~320–520 KB SRAM, 4 MB Flash)
- Exact variant is **not confirmed yet** — see [`docs/hardware.md`](docs/hardware.md).
- Default build target is set to `xtensa-esp32-none-elf`; switch when confirmed.

## Constraints & design

- `no_std` + `esp-hal` + `embassy` + `embassy-net` (no FreeRTOS).
- Zero-allocation / static buffers for packet parsing (`heapless` / raw slices).
- Stateless, on-the-fly chunk generation (no chunk storage in RAM).
- Flash-baked registries/dimension data in `.rodata`.
- Minimal scope: handshake, status ping (MOTD), login, play keep-alives,
  player position updates, small render distance (2–3 chunks). No mobs/redstone.

## Project layout

```
.
├── .cargo/config.toml      # target + runner (espflash) config
├── .github/workflows/      # CI (placeholder)
├── docs/                   # hardware notes, design notes
├── scripts/                # helper scripts (setup, flash, etc.)
├── src/                    # firmware source (to be implemented)
├── tests/                  # host-side tests (where possible)
├── .env.example            # Wi-Fi / server config template
├── .gitignore
├── Cargo.toml
├── rust-toolchain.toml
└── README.md
```

## Prerequisites (CachyOS / Arch Linux)

- Rust via `rustup` (stable host toolchain).
- Espressif Rust toolchain + tools:

```sh
# install espup + espflash (once)
cargo install espup espflash --locked

# install the Espressif toolchain (Xtensa targets)
espup install

# load the exported environment (add to your shell profile)
. $HOME/export-esp.sh
```

- `espflash` is configured as the cargo runner (see `.cargo/config.toml`).

## Build / flash (once implemented)

```sh
# make sure the esp toolchain env is loaded
. $HOME/export-esp.sh

# build (default target: xtensa-esp32-none-elf)
cargo build --release

# flash + monitor
cargo run --release
```

## Configuration

Copy `.env.example` to `.env` and fill in values (Wi-Fi credentials, etc.).
Do **not** commit `.env`.

## License

MIT (TBD).
