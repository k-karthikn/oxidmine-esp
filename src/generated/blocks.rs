// @generated — do not edit by hand. Generated from mc_26_3 reports by tools/gen_profile.py

#[derive(Clone, Copy, Debug)]
pub struct BlockDef {
    pub name: &'static str,
    pub registry_id: u16,
    pub default_state_id: u16,
    pub state_count: u16,
}

pub const BLOCK_AIR_REGISTRY_ID: u16 = 0;
pub const BLOCK_AIR_DEFAULT_STATE_ID: u16 = 0;
pub const BLOCK_BEDROCK_REGISTRY_ID: u16 = 36;
pub const BLOCK_BEDROCK_DEFAULT_STATE_ID: u16 = 88;
pub const BLOCK_DIRT_REGISTRY_ID: u16 = 9;
pub const BLOCK_DIRT_DEFAULT_STATE_ID: u16 = 10;
pub const BLOCK_GRASS_BLOCK_REGISTRY_ID: u16 = 8;
pub const BLOCK_GRASS_BLOCK_DEFAULT_STATE_ID: u16 = 9;

pub const BLOCKS: &[BlockDef] = &[
    BlockDef { name: "minecraft:air", registry_id: 0, default_state_id: 0, state_count: 1 },
    BlockDef { name: "minecraft:bedrock", registry_id: 36, default_state_id: 88, state_count: 1 },
    BlockDef { name: "minecraft:dirt", registry_id: 9, default_state_id: 10, state_count: 1 },
    BlockDef { name: "minecraft:grass_block", registry_id: 8, default_state_id: 9, state_count: 2 },
];
