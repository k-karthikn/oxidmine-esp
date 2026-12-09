# Hardware notes

## Target board (TO BE CONFIRMED)

The board was not auto-detectable when scaffolded (no USB serial device was
visible over `lsusb` / `/dev/ttyUSB*` / `/dev/ttyACM*` while the board was
connected with a red LED on). Confirm the exact chip before building.

### How to confirm

1. Use a **data-capable** USB cable (charge-only cables will power the LED but
   expose no serial device).
2. Check for a serial device:
   ```sh
   ls /dev/ttyUSB* /dev/ttyACM*
   lsusb
   ```
3. With `espflash` installed:
   ```sh
   espflash board-info
   # or
   espflash flash --monitor <firmware>   # (auto-detects)
   ```
4. With `esptool`:
   ```sh
   esptool.py --port /dev/ttyUSB0 chip_id
   ```

### Likely variants

| Variant   | Arch        | Cores | Target triple                 | Notes |
|-----------|-------------|-------|-------------------------------|-------|
| ESP32     | Xtensa LX6  | 2     | `xtensa-esp32-none-elf`       | ~320-520 KB SRAM, 4 MB flash (common) |
| ESP32-S2  | Xtensa LX7  | 1     | `xtensa-esp32s2-none-elf`     | USB-OTG native |
| ESP32-S3  | Xtensa LX7  | 2     | `xtensa-esp32s3-none-elf`     | vector instructions, more RAM options |
| ESP32-C3  | RISC-V      | 1     | `riscv32imc-unknown-none-elf` | different toolchain/target |

### Current default

The project currently defaults to **ESP32 (Xtensa LX6, `xtensa-esp32-none-elf`)**
per the initial project notes. Update these files when confirmed:

- `.cargo/config.toml` (`[build].target` and runner flags)
- `rust-toolchain.toml` (commented target list)
- `Cargo.toml` (chip-specific dependency features, e.g. `esp-hal` features)
- `docs/hardware.md` (this file)
