//! Ayvu - Declarative Comic Strip Generator
//! Inspired by Microsoft Comic Chat (1996)
//!
//! Transforms conversational plain text into expressive multi-panel comic strips.

pub mod assets;
pub mod backdrop;
pub mod balloon;
pub mod camera;
pub mod character;
pub mod editorial;
pub mod embedded;
pub mod layout;
pub mod model;
pub mod parser;
pub mod props;
pub mod renderer;
pub mod typography;

#[cfg(not(target_arch = "wasm32"))]
pub mod server;

#[cfg(not(target_arch = "wasm32"))]
pub mod config;

#[cfg(not(target_arch = "wasm32"))]
pub mod updater;

#[cfg(feature = "wasm")]
pub mod wasm;

pub const VERSION: &str = env!("AYVU_CANONICAL_VERSION");

pub fn version() -> &'static str {
    VERSION
}
