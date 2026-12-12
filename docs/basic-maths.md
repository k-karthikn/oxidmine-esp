## Basic math for this project (ESP32 + MC server)

### 1) Memory units (RAM/flash budgeting)
- `1 KB = 1024 bytes`, `1 MB = 1024 KB = 1,048,576 bytes`
- ESP32-D0WD-V3 (yours): **4 MB flash** total (shared), **~320 KB SRAM** usable (rough budget).
- Formula: `remaining = total - used`

**Example:** 4 buffers × 1536 bytes = `6144 bytes = 6 KB`.

### 2) Powers of two / hex (IDs, sizes)
- Powers of two: `2^8=256`, `2^16=65536`, `2^15=32768`
- Unsigned ranges: `u8 = 0..255`, `u16 = 0..65535`
- Hex is base 16 (`0-9, A-F`). Handy for IDs/protocol values.
- Conversion tip: `777 / 16 = 48 remainder 9` -> `777 = 0x309`.

### 3) Chunk/block coordinate math
- Minecraft chunk is `16 x 16` blocks horizontally.
- Chunk coord: `chunk_x = floor(x / 16)` (same for `z`)
- Local coord in chunk: `x mod 16` (range `0..15`)
- Chunks in view radius `r`: `(2r + 1)^2` (square around player)

**Example:** `r=2` -> `(5)^2 = 25` chunks.

### 4) Time / tick math
- Minecraft server tick: `20 ticks/sec`
- `1 tick = 1000 ms / 20 = 50 ms`
- `ticks = seconds * 20`

### 5) Data size math (generated profile)
- Total bytes = `count * bytes_per_item`
- Compare against budget (flash/RAM) in the same unit before deciding.

---

## Practice problems (solve yourself)

1. **Flash budget:** 4 MB flash total. Bootloader/partitions reserve 256 KB and your app is 920 KB. How much flash is left (KB)?
2. **RAM budget:** 320 KB SRAM budget. Wi-Fi/TCP uses 96 KB, stack uses 16 KB, and you allocate 4 fixed packet buffers of 1536 bytes each. How much RAM remains (KB)?
3. **View distance:** With view distance `r = 3`, how many chunks must be sent? What about `r = 2`?
4. **Player -> chunk:** Player position is `x = 37, z = -18`. What chunk coordinates `(chunk_x, chunk_z)` is the player in? (Use `floor`)
5. **Ticks:** How many ticks are in 15 seconds? How many milliseconds is 15 seconds?
6. **Hex/IDs:** Convert `26.3` protocol `777` to hex. Convert block state ID `9` to hex.
7. **Block-state count:** A flat column is `1 bedrock + 2 dirt + 1 grass_block = 4` non-air blocks. How many non-air blocks are in one `16x16` chunk column? In 25 chunks?
8. **VarInt size (basic):** VarInt stores 7 data bits per byte (+1 continue bit). Does value `127` fit in 1 byte? Does `128` fit in 1 byte? Why?

<details>
<summary>Answers</summary>

1. `4 MB = 4096 KB`. `4096 - 256 - 920 = 2920 KB` left.
2. `4 * 1536 = 6144 bytes = 6 KB`. Used = `96 + 16 + 6 = 118 KB`. Remaining = `320 - 118 = 202 KB`.
3. `r=3`: `(2*3+1)^2 = 7^2 = 49` chunks. `r=2`: `5^2 = 25` chunks.
4. `chunk_x = floor(37/16) = floor(2.3125) = 2`. `chunk_z = floor(-18/16) = floor(-1.125) = -2`. So `(2, -2)`.
5. `15 * 20 = 300 ticks`. `15 * 1000 = 15000 ms`.
6. `777 = 48*16 + 9 = 0x309`. `9 = 0x9`.
7. One chunk column: `16 * 16 * 4 = 1024` blocks. For 25 chunks: `1024 * 25 = 25600` non-air blocks.
8. `127` fits in 1 VarInt byte (7 data bits cover `0..127`). `128` needs 2 bytes because it exceeds 7 bits (`128` is the 8th-bit value).

</details>
