//! oxidmine-esp: bare-metal `no_std` Minecraft server for ESP32.
//!
//! Scaffold only — ESP32 entrypoint intentionally omitted for now.
//! Core protocol logic lives in the library (`src/lib.rs`).

#![cfg_attr(target_arch = "xtensa", no_std)]
#![cfg_attr(target_arch = "xtensa", no_main)]

#[cfg(target_arch = "xtensa")]
#[allow(unused_imports)]
use oxidmine_esp as _;

#[cfg(not(target_arch = "xtensa"))]
fn main() {
    // Host-side placeholder so `cargo test --target x86_64-unknown-linux-gnu` works.
}
