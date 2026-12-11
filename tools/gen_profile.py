#!/usr/bin/env python3
"""Generate minimal Rust const data for an oxidmine-esp profile.

Source of truth: mc_26_3 generated reports (host-side) + profile TOML.
Output: src/generated/*.rs (flash-baked const/static data for firmware).

This is intentionally small/MVP-focused: it generates selected IDs/constants,
not full Minecraft registries.
"""

from __future__ import annotations

import argparse
import json
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def load_toml(path: Path) -> dict:
    with path.open("rb") as f:
        return tomllib.load(f)


def load_json(path: Path) -> dict:
    with path.open("r", encoding="utf-8") as f:
        return json.load(f)


def rust_str(s: str) -> str:
    return s.replace("\\", "\\\\").replace('"', '\\"')


def const_name(prefix: str, ident: str) -> str:
    # minecraft:grass_block -> PREFIX_GRASS_BLOCK
    name = ident.split(":", 1)[-1]
    out = []
    for ch in name:
        out.append(ch.upper() if ch.isalnum() else "_")
    cleaned = "".join(out).strip("_")
    while "__" in cleaned:
        cleaned = cleaned.replace("__", "_")
    return f"{prefix}_{cleaned}"


def ensure_dir(path: Path) -> None:
    path.mkdir(parents=True, exist_ok=True)


def write_rs(path: Path, content: str) -> None:
    path.write_text(content, encoding="utf-8")


def resolve_blocks(profile: dict, reports_dir: Path) -> list[dict]:
    blocks_report = load_json(reports_dir / "blocks.json")
    registries = load_json(reports_dir / "registries.json")
    block_reg = registries.get("minecraft:block", {}).get("entries", {})

    selected = profile.get("content", {}).get("blocks", [])
    resolved = []
    for name in selected:
        if name not in block_reg:
            raise SystemExit(f"block not found in minecraft:block registry: {name}")
        if name not in blocks_report:
            raise SystemExit(f"block not found in blocks report: {name}")
        reg_id = block_reg[name]["protocol_id"]
        states = blocks_report[name].get("states", [])
        if not states:
            raise SystemExit(f"block has no states: {name}")
        default = next((s for s in states if s.get("default")), states[0])
        state_id = default["id"]
        props = default.get("properties", {})
        resolved.append(
            {
                "name": name,
                "registry_id": reg_id,
                "default_state_id": state_id,
                "default_properties": props,
                "state_count": len(states),
            }
        )
    return resolved


# MVP packet selection (expand as implementation grows).
# Format: (const_suffix, phase, side, packet_name)
PACKETS = [
    # handshake
    ("HANDSHAKE_SB_INTENTION", "handshake", "serverbound", "minecraft:intention"),
    # status
    ("STATUS_SB_STATUS_REQUEST", "status", "serverbound", "minecraft:status_request"),
    ("STATUS_SB_PING_REQUEST", "status", "serverbound", "minecraft:ping_request"),
    ("STATUS_CB_STATUS_RESPONSE", "status", "clientbound", "minecraft:status_response"),
    ("STATUS_CB_PONG_RESPONSE", "status", "clientbound", "minecraft:pong_response"),
    # login
    ("LOGIN_SB_HELLO", "login", "serverbound", "minecraft:hello"),
    ("LOGIN_SB_LOGIN_ACKNOWLEDGED", "login", "serverbound", "minecraft:login_acknowledged"),
    ("LOGIN_CB_HELLO", "login", "clientbound", "minecraft:hello"),
    ("LOGIN_CB_LOGIN_FINISHED", "login", "clientbound", "minecraft:login_finished"),
    ("LOGIN_CB_LOGIN_DISCONNECT", "login", "clientbound", "minecraft:login_disconnect"),
    ("LOGIN_CB_LOGIN_COMPRESSION", "login", "clientbound", "minecraft:login_compression"),
    # configuration (26.3 flow)
    ("CONFIG_SB_CLIENT_INFORMATION", "configuration", "serverbound", "minecraft:client_information"),
    ("CONFIG_SB_FINISH_CONFIGURATION", "configuration", "serverbound", "minecraft:finish_configuration"),
    ("CONFIG_CB_FINISH_CONFIGURATION", "configuration", "clientbound", "minecraft:finish_configuration"),
    ("CONFIG_CB_REGISTRY_DATA", "configuration", "clientbound", "minecraft:registry_data"),
    ("CONFIG_CB_KNOWN_PACKS", "configuration", "clientbound", "minecraft:select_known_packs"),
    ("CONFIG_SB_KNOWN_PACKS", "configuration", "serverbound", "minecraft:select_known_packs"),
    # play (minimal)
    ("PLAY_SB_KEEP_ALIVE", "play", "serverbound", "minecraft:keep_alive"),
    ("PLAY_SB_MOVE_PLAYER_POS", "play", "serverbound", "minecraft:move_player_pos"),
    ("PLAY_SB_MOVE_PLAYER_POS_ROT", "play", "serverbound", "minecraft:move_player_pos_rot"),
    ("PLAY_SB_MOVE_PLAYER_STATUS_ONLY", "play", "serverbound", "minecraft:move_player_status_only"),
    ("PLAY_CB_KEEP_ALIVE", "play", "clientbound", "minecraft:keep_alive"),
    ("PLAY_CB_LOGIN", "play", "clientbound", "minecraft:login"),
    ("PLAY_CB_GAME_EVENT", "play", "clientbound", "minecraft:game_event"),
    ("PLAY_CB_LEVEL_CHUNK_WITH_LIGHT", "play", "clientbound", "minecraft:level_chunk_with_light"),
    ("PLAY_CB_PLAYER_POSITION", "play", "clientbound", "minecraft:player_position"),
    ("PLAY_CB_SET_CHUNK_CACHE_CENTER", "play", "clientbound", "minecraft:set_chunk_cache_center"),
    ("PLAY_CB_DISCONNECT", "play", "clientbound", "minecraft:disconnect"),
]


def resolve_packets(reports_dir: Path) -> list[dict]:
    packets = load_json(reports_dir / "packets.json")
    out = []
    for suffix, phase, side, name in PACKETS:
        phase_obj = packets.get(phase)
        if phase_obj is None:
            raise SystemExit(f"packet phase missing: {phase}")
        side_obj = phase_obj.get(side)
        if side_obj is None or name not in side_obj:
            raise SystemExit(f"packet missing: {phase}/{side} {name}")
        pid = side_obj[name]["protocol_id"]
        out.append({
            "const": suffix,
            "phase": phase,
            "side": side,
            "name": name,
            "id": pid,
        })
    return out


def gen_profile_rs(profile: dict) -> str:
    meta = profile.get("meta", {})
    net = profile.get("network", {})
    world = profile.get("world", {})
    feats = profile.get("features", {})
    name = rust_str(meta.get("name", "unknown"))
    mc = rust_str(meta.get("mc_version", ""))
    proto = int(meta.get("protocol_version", 0))
    world_ver = int(meta.get("world_version", 0))
    max_players = int(net.get("max_players", 1))
    view_distance = int(net.get("view_distance", 2))
    motd = rust_str(net.get("motd", "oxidmine-esp"))
    dim = rust_str(world.get("dimension", ""))
    biome = rust_str(world.get("biome", ""))
    generator = rust_str(world.get("generator", ""))
    spawn = world.get("spawn", {})
    sx = int(spawn.get("x", 0))
    sy = int(spawn.get("y", 80))
    sz = int(spawn.get("z", 0))
    flags = []
    for k in ["status", "login", "keep_alive", "chunks", "movement", "mobs"]:
        flags.append(f"pub const FEAT_{k.upper()}: bool = {'true' if bool(feats.get(k, False)) else 'false'};")
    flags_s = "\n".join(flags)
    return f"""// @generated — do not edit by hand. Generated from profiles/*.toml by tools/gen_profile.py

pub const PROFILE_NAME: &str = \"{name}\";
pub const MC_VERSION: &str = \"{mc}\";
pub const PROTOCOL_VERSION: i32 = {proto};
pub const WORLD_VERSION: i32 = {world_ver};

pub const MAX_PLAYERS: u8 = {max_players};
pub const VIEW_DISTANCE: u8 = {view_distance};
pub const MOTD: &str = \"{motd}\";

pub const DIMENSION: &str = \"{dim}\";
pub const BIOME: &str = \"{biome}\";
pub const WORLD_GENERATOR: &str = \"{generator}\";

pub const SPAWN_X: i32 = {sx};
pub const SPAWN_Y: i32 = {sy};
pub const SPAWN_Z: i32 = {sz};

{flags_s}
"""


def gen_blocks_rs(blocks: list[dict]) -> str:
    lines = [
        "// @generated — do not edit by hand. Generated from mc_26_3 reports by tools/gen_profile.py",
        "",
        "#[derive(Clone, Copy, Debug)]",
        "pub struct BlockDef {",
        "    pub name: &'static str,",
        "    pub registry_id: u16,",
        "    pub default_state_id: u16,",
        "    pub state_count: u16,",
        "}",
        "",
    ]
    for b in blocks:
        ident = b["name"]
        base = const_name("BLOCK", ident)
        lines.append(f"pub const {base}_REGISTRY_ID: u16 = {b['registry_id']};")
        lines.append(f"pub const {base}_DEFAULT_STATE_ID: u16 = {b['default_state_id']};")
    lines.append("")
    lines.append("pub const BLOCKS: &[BlockDef] = &[")
    for b in blocks:
        lines.append(
            f"    BlockDef {{ name: \"{rust_str(b['name'])}\", registry_id: {b['registry_id']}, default_state_id: {b['default_state_id']}, state_count: {b['state_count']} }},"
        )
    lines.append("];")
    lines.append("")
    return "\n".join(lines)


def gen_packets_rs(packets: list[dict]) -> str:
    lines = [
        "// @generated — do not edit by hand. Generated from mc_26_3 reports by tools/gen_profile.py",
        "",
        "#[derive(Clone, Copy, Debug)]",
        "pub struct PacketDef {",
        "    pub name: &'static str,",
        "    pub phase: &'static str,",
        "    pub side: &'static str,",
        "    pub id: i32,",
        "}",
        "",
    ]
    for p in packets:
        lines.append(f"pub const {p['const']}: i32 = {p['id']}; // {p['phase']} {p['side']}")
    lines.append("")
    lines.append("pub const PACKETS: &[PacketDef] = &[")
    for p in packets:
        lines.append(
            f"    PacketDef {{ name: \"{rust_str(p['name'])}\", phase: \"{p['phase']}\", side: \"{p['side']}\", id: {p['id']} }},"
        )
    lines.append("];")
    lines.append("")
    return "\n".join(lines)


def gen_mod_rs() -> str:
    return """// @generated — do not edit by hand.
pub mod blocks;
pub mod packets;
pub mod profile;
"""


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--profile", default="profiles/overworld_mvp.toml", help="Profile TOML path (relative to repo root)")
    ap.add_argument("--out", default="src/generated", help="Output directory (relative to repo root)")
    args = ap.parse_args()

    profile_path = (ROOT / args.profile).resolve()
    profile = load_toml(profile_path)

    meta = profile.get("meta", {})
    if meta.get("mc_version") != "26.3":
        raise SystemExit(f"unsupported mc_version: {meta.get('mc_version')!r} (expected '26.3')")
    if int(meta.get("protocol_version", -1)) != 777:
        raise SystemExit(f"unsupported protocol_version: {meta.get('protocol_version')!r} (expected 777)")

    source = profile.get("source", {})
    reports_dir = (ROOT / source.get("reports_dir", "mc_26_3/generated/reports")).resolve()
    for req in ["packets.json", "blocks.json", "registries.json"]:
        if not (reports_dir / req).exists():
            raise SystemExit(f"missing report: {reports_dir / req}")

    blocks = resolve_blocks(profile, reports_dir)
    packets = resolve_packets(reports_dir)

    out_dir = (ROOT / args.out).resolve()
    ensure_dir(out_dir)
    write_rs(out_dir / "mod.rs", gen_mod_rs())
    write_rs(out_dir / "profile.rs", gen_profile_rs(profile))
    write_rs(out_dir / "blocks.rs", gen_blocks_rs(blocks))
    write_rs(out_dir / "packets.rs", gen_packets_rs(packets))

    print(f"profile: {profile_path.relative_to(ROOT)}")
    print(f"reports: {reports_dir.relative_to(ROOT)}")
    print(f"out:     {out_dir.relative_to(ROOT)}")
    print(f"blocks:  {len(blocks)}")
    for b in blocks:
        print(f"  - {b['name']}: reg={b['registry_id']} default_state={b['default_state_id']} states={b['state_count']}")
    print(f"packets: {len(packets)}")
    print("ok")


if __name__ == "__main__":
    main()
