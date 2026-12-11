# Design notes (draft)

## Constraints

- ESP32-D0WD-V3 (confirmed): Xtensa LX6 dual-core + LP core, 240 MHz, 4 MB flash.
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

- Minecraft Java protocol version to target (local 26.3 reference: protocol 777, world 5023; see `docs/finds.md`).
- Single-player-only vs. a tiny max player count.
- World generation: flat / superflat-like vs. minimal noise terrain.
- Exact Wi-Fi/networking stack configuration and memory budget once dependencies are pinned.

## Decisions

- **Offline/Horizon-compatible mode only.** No Mojang/MSA authentication, no session server calls, no online-mode encryption handshake. Keep login minimal to save RAM/CPU/flash.
