//! Android entry point. `#[bevy_main]` generates `android_main`, which stores the
//! `AndroidApp` handle (used for the save directory) and starts the game.
#![cfg(target_os = "android")]

use bevy::prelude::bevy_main;

#[bevy_main]
fn main() {
    dominion_game::run();
}
