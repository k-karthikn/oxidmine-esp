# Protocol MVP (Milestone 1: Status Ping)

Scope: **offline/Horizon-compatible status ping only** for MC Java `26.3` (protocol `777`). No Mojang auth, no encryption, no login/config/play.

## Flow

1. TCP connect (client -> server)
2. `C -> S` Handshake: `minecraft:intention` (`next_state = 1` status)
3. `C -> S` Status Request: `minecraft:status_request`
4. `S -> C` Status Response: `minecraft:status_response` (JSON)
5. `C -> S` Ping Request: `minecraft:ping_request` (`payload` long)
6. `S -> C` Pong Response: `minecraft:pong_response` (echo same `payload`)
7. Close connection

## Packets (26.3 IDs)

- `handshake` serverbound `minecraft:intention` = `0`
- `status` serverbound `minecraft:status_request` = `0`
- `status` serverbound `minecraft:ping_request` = `1`
- `status` clientbound `minecraft:status_response` = `0`
- `status` clientbound `minecraft:pong_response` = `1`

## Status JSON (minimal)

```json
{
  "version": { "name": "26.3", "protocol": 777 },
  "players": { "max": 1, "online": 0 },
  "description": { "text": "oxidmine-esp" }
}
```

`description.text` comes from profile `MOTD`. Keep response small/fixed where possible.

## Limits (MVP)

- Max players: `1` (reported `online` can stay `0`)
- Connections: handle `1` at a time (simple)
- Fixed buffers only (no heap)
- Max packet length: `1024` bytes (reject/drop larger)
- VarInt: 5-byte max
- Offline only: no session server, no encryption, no compression

## Out of scope (milestone 1)

- Login / configuration / play
- Chunks, movement, keep-alive
- Registries/registry payloads
- Mobs, combat, chat, commands
