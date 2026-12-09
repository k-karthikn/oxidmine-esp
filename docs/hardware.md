# Hardware notes

## Target board (CONFIRMED)

- **Chip:** ESP32-D0WD-V3 (revision v3.1) — original ESP32, Xtensa LX6
- **Cores:** Dual core + LP core, 240 MHz
- **Crystal:** 40 MHz
- **Flash:** 4 MB
- **Features:** Wi-Fi, BT, Vref calibration in eFuse, coding scheme none
- **MAC:** 84:1f:e8:39:81:3c
- **USB-UART bridge:** Silicon Labs CP210x (`10c4:ea60`) on `/dev/ttyUSB0`

Confirmed via `espflash board-info` / `esptool chip-id`.

## Build target

Use the original ESP32 Xtensa target:

- **Target triple:** `xtensa-esp32-none-elf` (default, already configured)
- **esp-hal feature:** `esp32` (when adding dependencies)

No config change needed; the scaffold already defaults to this target.

## Serial access (Linux)

The board shows up as `/dev/ttyUSB0` (CP210x). Your user needs access to the
serial device:

```sh
# permanent (then log out/in, or run `newgrp uucp` for the current shell)
sudo usermod -aG uucp $USER
```

## How to re-check

```sh
ls /dev/ttyUSB* /dev/ttyACM*
lsusb
espflash board-info
# or
esptool --port /dev/ttyUSB0 chip-id
```

## Variant reference

| Variant   | Arch        | Cores | Target triple                 | Notes |
|-----------|-------------|-------|-------------------------------|-------|
| ESP32     | Xtensa LX6  | 2     | `xtensa-esp32-none-elf`       | **this board** |
| ESP32-S2  | Xtensa LX7  | 1     | `xtensa-esp32s2-none-elf`     | USB-OTG native |
| ESP32-S3  | Xtensa LX7  | 2     | `xtensa-esp32s3-none-elf`     | vector instructions, more RAM options |
| ESP32-C3  | RISC-V      | 1     | `riscv32imc-unknown-none-elf` | different toolchain/target |

## Files to update if the target changes

- `.cargo/config.toml` (`[build].target` and runner flags)
- `rust-toolchain.toml` (commented target list)
- `Cargo.toml` (chip-specific dependency features, e.g. `esp-hal` features)
- `docs/hardware.md` (this file)
