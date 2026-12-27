use std::sync::atomic::{AtomicBool, Ordering};

use clap_sys::host::clap_host;
use parking_lot::Mutex;

use crate::common::EventToHost;

use super::plugin::EventToHostProducer;

pub struct ClapGuiSyncHandle {
    pub producer: Mutex<EventToHostProducer>,
    // SAFETY: calling request_process is thread-safe according to clap spec
    pub host: *const clap_host,
    /// For on_main_thread
    pub rescan_values: AtomicBool,
    pub state_changed: AtomicBool,
}

unsafe impl Send for ClapGuiSyncHandle {}
unsafe impl Sync for ClapGuiSyncHandle {}

#[cfg_attr(not(feature = "gui"), allow(dead_code))]
impl ClapGuiSyncHandle {
    /// The host may be told of these on the main thread only
    fn request_callback(&self, flag: &AtomicBool) {
        flag.store(true, Ordering::SeqCst);

        unsafe {
            if let Some(request_callback) = (*self.host).request_callback {
                request_callback(self.host);
            }
        }
    }

    fn rescan_values(&self) {
        self.request_callback(&self.rescan_values);
    }

    fn state_changed(&self) {
        self.request_callback(&self.state_changed);
    }

    fn send_event(&self, event: EventToHost) {
        if let Err(_) = self.producer.lock().push(event) {
            ::log::error!("ClapGuiSyncHandle can't send event due to full buffer");
        }

        unsafe {
            let host = &*(self.host);

            if let Some(request_process) = host.request_process.as_ref() {
                request_process(self.host);
            }
        }
    }

    fn send_events<I: IntoIterator<Item = EventToHost>>(&self, events: I) {
        let mut events = events.into_iter();

        self.producer.lock().push_iter(&mut events);

        if events.next().is_some() {
            ::log::error!("ClapGuiSyncHandle can't send event or events due to full buffer");
        }

        unsafe {
            let host = &*(self.host);

            if let Some(request_process) = host.request_process.as_ref() {
                request_process(self.host);
            }
        }
    }
}

#[cfg(feature = "gui")]
mod gui {
    use std::{path::PathBuf, sync::Arc};

    use compact_str::CompactString;

    use crate::{
        parameters::WrappedParameter,
        settings::Settings,
        sync::{change_info::MAX_NUM_PARAMETERS, GuiSyncHandle, SyncState},
    };

    use super::*;

    impl GuiSyncHandle for Arc<SyncState<ClapGuiSyncHandle>> {
        fn begin_edit(&self, parameter: WrappedParameter) {
            if let Some(handle) = &self.host {
                handle.send_event(EventToHost::StartAutomating(parameter.key()))
            }
        }
        fn end_edit(&self, parameter: WrappedParameter) {
            if let Some(handle) = &self.host {
                handle.send_event(EventToHost::EndAutomating(parameter.key()))
            }
        }
        fn set_parameter(&self, parameter: WrappedParameter, value: f32) {
            if let Some(host) = &self.host {
                host.send_event(EventToHost::Automate(parameter.key(), value));
            }

            self.patches
                .set_parameter_from_gui(parameter.index() as usize, value);
        }
        fn set_parameter_immediate(&self, parameter: WrappedParameter, value: f32) {
            if let Some(host) = &self.host {
                let key = parameter.key();

                host.send_events([
                    EventToHost::StartAutomating(key),
                    EventToHost::Automate(key, value),
                    EventToHost::EndAutomating(key),
                ]);
            }

            self.patches
                .set_parameter_from_gui(parameter.index() as usize, value);
        }
        fn parse_parameter_from_text(
            &self,
            parameter: WrappedParameter,
            text: &str,
        ) -> Option<f32> {
            let parser = self
                .patches
                .get_current_patch()
                .parameters
                .get(&parameter.key())?
                .value_from_text;

            parser(text)
        }
        fn get_parameter_text_choices(
            &self,
            parameter: WrappedParameter,
        ) -> Option<Vec<CompactString>> {
            self.patches
                .get_current_patch()
                .parameters
                .get(&parameter.key())
                .and_then(|p| p.text_choices.clone())
        }
        fn set_parameter_audio_only(&self, parameter: WrappedParameter, value: f32) {
            self.patches
                .set_parameter_from_gui(parameter.index() as usize, value);
        }
        fn get_parameter(&self, parameter: WrappedParameter) -> f32 {
            self.patches
                .get_parameter_value(parameter.index() as usize)
                .unwrap() // FIXME: unwrap
        }
        fn format_parameter_value(&self, parameter: WrappedParameter, value: f32) -> CompactString {
            self.patches
                .format_parameter_value(parameter.index() as usize, value)
                .unwrap() // FIXME: unwrap
        }
        fn get_patches(&self) -> (usize, Vec<CompactString>) {
            let index = self.patches.get_patch_index();
            let names = self.patches.get_patch_names();

            (index, names)
        }
        fn set_patch_index(&self, index: usize) {
            self.patches.set_patch_index(index);

            if let Some(host) = &self.host {
                host.rescan_values();
            }
        }
        fn get_current_patch_name(&self) -> CompactString {
            self.patches.get_current_patch_name()
        }
        fn set_current_patch_name(&self, name: &str) {
            self.patches.set_patch_name(name);

            if let Some(host) = &self.host {
                host.state_changed();
            }
        }
        fn get_changed_parameters(&self) -> Option<[Option<f32>; MAX_NUM_PARAMETERS]> {
            self.patches.get_changed_parameters_from_gui()
        }
        fn have_patches_changed(&self) -> bool {
            self.patches.have_patches_changed()
        }
        fn get_gui_settings(&self) -> crate::gui::GuiSettings {
            Settings::load_or_default().gui
        }
        fn export_patch(&self) -> (CompactString, Vec<u8>) {
            let name = self.patches.get_current_patch().get_fxp_filename();
            let data = self.patches.get_current_patch().export_fxp_bytes();

            (name, data)
        }
        fn export_bank(&self) -> Vec<u8> {
            self.patches.export_fxb_bytes()
        }
        fn import_bank_or_patches_from_paths(&self, paths: &[PathBuf]) {
            self.patches.import_bank_or_patches_from_paths(paths);

            if let Some(host) = &self.host {
                host.rescan_values();
            }
        }
        fn clear_patch(&self) {
            self.patches.clear_current_patch();

            if let Some(host) = &self.host {
                host.rescan_values();
            }
        }
        fn clear_bank(&self) {
            self.patches.clear_bank();

            if let Some(host) = &self.host {
                host.rescan_values();
            }
        }
    }
}
