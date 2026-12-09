# Design notes (draft)

## Constraints

- ESP32-class MCU: ~320-520 KB SRAM, ~4 MB flash (exact chip TBD).
- Bare metal Rust: `no_std`, no FreeRTOS.
- Stack: `esp-hal` + `embassy` (async executor) + `embassy-net` (Wi-Fi + TCP).

## Strategy (CPU-for-RAM trade-off)

1. **Zero-allocation / static buffers** — fixed-size stack/static buffers for
   TCP packet parsing and serialization (`heapless` or raw slices). No
   per-packet heap churn.
2. **Stateless on-the-fly chunks** — never store full chunks in RAM. Generate
   block data procedurally on demand (seeded PRNG / fast math), send, drop.
3. **Flash-baked registries** — minimal Minecraft registry/dimension data
   compiled as `const` byte arrays in `.rodata` (flash), 0 SRAM cost.
4. **Minimal protocol scope** — Handshake, Status Ping (MOTD), Login, Play
   keep-alives, player position updates, small view distance (2-3 chunks).
   No complex mob AI, no redstone.

## Open decisions (confirm before implementing)

- Exact ESP32 variant (ESP32 / S2 / S3 / C3?) -> affects target, HAL crate, RAM budget.
- Minecraft Java protocol version to target.
- Single-player-only vs. a tiny max player count.
- World generation: flat / superflat-like vs. minimal noise terrain.
- Authentication: offline-mode only (expected for MCU).
