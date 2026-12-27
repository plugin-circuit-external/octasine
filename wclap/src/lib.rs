//! What is only for WebAssembly. circuit-forge runs the whole plugin in both halves: in the module without the feature `gui`,
//! in the page without audio. See docs/rust-clap.md there.

use crate::plugin::clap::CLAP_ENTRY;

#[cfg(target_os = "emscripten")]
pub mod page;
pub mod patches;

/// For the settings
pub const FOLDER: &str = "/presets/octasine";

#[cfg(target_os = "wasi")]
fn page_setup(_plugin: *const std::ffi::c_void) -> wclap_page::module::PageSetup {
    wclap_page::module::PageSetup {
        folder: Some(FOLDER.into()),
        // GUI_WIDTH and GUI_HEIGHT
        ..wclap_page::module::PageSetup::new(984, 660)
    }
}

wclap_page::export_plugin!(CLAP_ENTRY, page_setup);
