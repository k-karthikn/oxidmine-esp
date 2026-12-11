// @generated — do not edit by hand. Generated from mc_26_3 reports by tools/gen_profile.py

#[derive(Clone, Copy, Debug)]
pub struct PacketDef {
    pub name: &'static str,
    pub phase: &'static str,
    pub side: &'static str,
    pub id: i32,
}

pub const HANDSHAKE_SB_INTENTION: i32 = 0; // handshake serverbound
pub const STATUS_SB_STATUS_REQUEST: i32 = 0; // status serverbound
pub const STATUS_SB_PING_REQUEST: i32 = 1; // status serverbound
pub const STATUS_CB_STATUS_RESPONSE: i32 = 0; // status clientbound
pub const STATUS_CB_PONG_RESPONSE: i32 = 1; // status clientbound
pub const LOGIN_SB_HELLO: i32 = 0; // login serverbound
pub const LOGIN_SB_LOGIN_ACKNOWLEDGED: i32 = 3; // login serverbound
pub const LOGIN_CB_HELLO: i32 = 1; // login clientbound
pub const LOGIN_CB_LOGIN_FINISHED: i32 = 2; // login clientbound
pub const LOGIN_CB_LOGIN_DISCONNECT: i32 = 0; // login clientbound
pub const LOGIN_CB_LOGIN_COMPRESSION: i32 = 3; // login clientbound
pub const CONFIG_SB_CLIENT_INFORMATION: i32 = 0; // configuration serverbound
pub const CONFIG_SB_FINISH_CONFIGURATION: i32 = 3; // configuration serverbound
pub const CONFIG_CB_FINISH_CONFIGURATION: i32 = 3; // configuration clientbound
pub const CONFIG_CB_REGISTRY_DATA: i32 = 7; // configuration clientbound
pub const CONFIG_CB_KNOWN_PACKS: i32 = 15; // configuration clientbound
pub const CONFIG_SB_KNOWN_PACKS: i32 = 7; // configuration serverbound
pub const PLAY_SB_KEEP_ALIVE: i32 = 28; // play serverbound
pub const PLAY_SB_MOVE_PLAYER_POS: i32 = 30; // play serverbound
pub const PLAY_SB_MOVE_PLAYER_POS_ROT: i32 = 31; // play serverbound
pub const PLAY_SB_MOVE_PLAYER_STATUS_ONLY: i32 = 33; // play serverbound
pub const PLAY_CB_KEEP_ALIVE: i32 = 45; // play clientbound
pub const PLAY_CB_LOGIN: i32 = 50; // play clientbound
pub const PLAY_CB_GAME_EVENT: i32 = 39; // play clientbound
pub const PLAY_CB_LEVEL_CHUNK_WITH_LIGHT: i32 = 46; // play clientbound
pub const PLAY_CB_PLAYER_POSITION: i32 = 73; // play clientbound
pub const PLAY_CB_SET_CHUNK_CACHE_CENTER: i32 = 96; // play clientbound
pub const PLAY_CB_DISCONNECT: i32 = 32; // play clientbound

pub const PACKETS: &[PacketDef] = &[
    PacketDef { name: "minecraft:intention", phase: "handshake", side: "serverbound", id: 0 },
    PacketDef { name: "minecraft:status_request", phase: "status", side: "serverbound", id: 0 },
    PacketDef { name: "minecraft:ping_request", phase: "status", side: "serverbound", id: 1 },
    PacketDef { name: "minecraft:status_response", phase: "status", side: "clientbound", id: 0 },
    PacketDef { name: "minecraft:pong_response", phase: "status", side: "clientbound", id: 1 },
    PacketDef { name: "minecraft:hello", phase: "login", side: "serverbound", id: 0 },
    PacketDef { name: "minecraft:login_acknowledged", phase: "login", side: "serverbound", id: 3 },
    PacketDef { name: "minecraft:hello", phase: "login", side: "clientbound", id: 1 },
    PacketDef { name: "minecraft:login_finished", phase: "login", side: "clientbound", id: 2 },
    PacketDef { name: "minecraft:login_disconnect", phase: "login", side: "clientbound", id: 0 },
    PacketDef { name: "minecraft:login_compression", phase: "login", side: "clientbound", id: 3 },
    PacketDef { name: "minecraft:client_information", phase: "configuration", side: "serverbound", id: 0 },
    PacketDef { name: "minecraft:finish_configuration", phase: "configuration", side: "serverbound", id: 3 },
    PacketDef { name: "minecraft:finish_configuration", phase: "configuration", side: "clientbound", id: 3 },
    PacketDef { name: "minecraft:registry_data", phase: "configuration", side: "clientbound", id: 7 },
    PacketDef { name: "minecraft:select_known_packs", phase: "configuration", side: "clientbound", id: 15 },
    PacketDef { name: "minecraft:select_known_packs", phase: "configuration", side: "serverbound", id: 7 },
    PacketDef { name: "minecraft:keep_alive", phase: "play", side: "serverbound", id: 28 },
    PacketDef { name: "minecraft:move_player_pos", phase: "play", side: "serverbound", id: 30 },
    PacketDef { name: "minecraft:move_player_pos_rot", phase: "play", side: "serverbound", id: 31 },
    PacketDef { name: "minecraft:move_player_status_only", phase: "play", side: "serverbound", id: 33 },
    PacketDef { name: "minecraft:keep_alive", phase: "play", side: "clientbound", id: 45 },
    PacketDef { name: "minecraft:login", phase: "play", side: "clientbound", id: 50 },
    PacketDef { name: "minecraft:game_event", phase: "play", side: "clientbound", id: 39 },
    PacketDef { name: "minecraft:level_chunk_with_light", phase: "play", side: "clientbound", id: 46 },
    PacketDef { name: "minecraft:player_position", phase: "play", side: "clientbound", id: 73 },
    PacketDef { name: "minecraft:set_chunk_cache_center", phase: "play", side: "clientbound", id: 96 },
    PacketDef { name: "minecraft:disconnect", phase: "play", side: "clientbound", id: 32 },
];
