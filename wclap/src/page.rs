//! The editor's dialogs: rfd and tinyfiledialogs don't exist in a page.

use std::future::poll_fn;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::task::Poll;

pub use wclap_page::page::save_file;

/// Before the settings are read
pub fn plugin_created() {
    wclap_page::page::sync_folder(super::FOLDER);
}

/// The answer to a dialog. iced_baseview looks for it before each picture
async fn answer<T: Send + 'static>(open: impl FnOnce(Box<dyn FnOnce(T)>) + Send) -> T {
    let answer = Arc::new(Mutex::new(None));
    let to = answer.clone();

    open(Box::new(move |value| *to.lock().unwrap() = Some(value)));

    poll_fn(move |_| match answer.lock().unwrap().take() {
        Some(value) => Poll::Ready(value),
        None => Poll::Pending,
    })
    .await
}

pub async fn ask_text(title: &str, initial: &str) -> Option<String> {
    answer(|done| wclap_page::page::ask_text(title, initial, done)).await
}

/// Patches and banks, as files in the page's memory
pub async fn pick_files() -> Option<Vec<PathBuf>> {
    let picked = answer(|done| wclap_page::page::pick_files(&["fxp", "fxb"], true, done)).await;

    // The files before these aren't needed any more
    let _ = std::fs::remove_dir_all("/import");

    let mut paths = Vec::new();

    for (index, file) in picked.into_iter().enumerate() {
        // The importer reads the extension only
        let folder = PathBuf::from(format!("/import/{index}"));
        let path = folder.join(PathBuf::from(&file.name).file_name()?);

        std::fs::create_dir_all(&folder).ok()?;
        std::fs::write(&path, &file.contents).ok()?;

        paths.push(path);
    }

    (!paths.is_empty()).then_some(paths)
}
