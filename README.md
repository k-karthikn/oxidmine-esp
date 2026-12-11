# oxidmine-esp

A bare-metal, `no_std` Minecraft server for ESP32, written in Rust.

> Status: **bootstrap / scaffold only** — no implementation code yet.

## Goal

Run a lightweight, custom Minecraft server (inspired by Horizon / bareiron)
directly on an ESP32 microcontroller using bare-metal Rust (`no_std`).

## Target hardware

- **Chip (confirmed):** ESP32-D0WD-V3 (rev v3.1), Xtensa LX6 dual-core + LP core, 240 MHz
- **Flash:** 4 MB
- **USB-UART:** Silicon Labs CP210x (`10c4:ea60`, usually `/dev/ttyUSB0`)
- **Build target:** `xtensa-esp32-none-elf` (default, configured)
- Details: [`docs/hardware.md`](docs/hardware.md)

## Constraints & design

- `no_std` + `esp-hal` + `embassy` + `embassy-net` (no FreeRTOS).
- Zero-allocation / static buffers for packet parsing (`heapless` / raw slices).
- Stateless, on-the-fly chunk generation (no chunk storage in RAM).
- Flash-baked registries/dimension data in `.rodata`.
- Minimal scope: handshake, status ping (MOTD), login, play keep-alives,
  player position updates, small render distance (2–3 chunks). No mobs/redstone.

See [`docs/design.md`](docs/design.md) and [`docs/finds.md`](docs/finds.md).

## Project layout

```
.
├── .cargo/config.toml      # target + runner (espflash) config
├── .github/workflows/      # CI (placeholder)
├── docs/                   # hardware/design/protocol reference notes
├── scripts/                # helper scripts (setup, flash, etc.)
├── src/                    # firmware source (to be implemented)
├── tests/                  # host-side tests (where possible)
├── .env.example            # Wi-Fi / server config template
├── .gitignore
├── AGENTS.md               # agent/contributor instructions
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

- Fish shell: you can source `~/.config/fish/conf.d/espup.fish` (if configured) instead of the bash export.
- `espflash` is configured as the cargo runner (see `.cargo/config.toml`).
- For serial flashing as a normal user, ensure your user is in the `uucp` group (then re-login): `sudo usermod -aG uucp $USER`.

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
