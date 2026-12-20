//! Android entry point and eframe host for XO.

use xo_ui::UiState;

#[derive(Default)]
pub struct XoAppState {
    pub ui_state: UiState,
}

#[cfg(target_os = "android")]
mod android {
    use super::UiState;
    use eframe::egui;
    use std::path::PathBuf;

    struct AndroidXoApp {
        ui_state: UiState,
        database: Option<xo_data::Database>,
    }

    impl AndroidXoApp {
        fn new(data_directory: Option<PathBuf>) -> Self {
            let database = data_directory.and_then(|directory| {
                if let Err(error) = std::fs::create_dir_all(&directory) {
                    log::error!("Could not create XO data directory: {error}");
                    return None;
                }

                match xo_data::open_database(directory.join("xo.sqlite3")) {
                    Ok(connection) => Some(connection),
                    Err(error) => {
                        log::error!("Could not open XO archive database: {error}");
                        None
                    }
                }
            });

            let mut app = Self {
                ui_state: UiState::default(),
                database,
            };
            app.refresh_tracks();
            app
        }

        fn refresh_tracks(&mut self) {
            let Some(database) = self.database.as_ref() else {
                self.ui_state.status_message =
                    Some("Local archive storage is unavailable on this device.".into());
                return;
            };

            match xo_data::list_tracks(database) {
                Ok(tracks) => self.ui_state.tracks = tracks,
                Err(error) => {
                    log::error!("Could not load XO tracks: {error}");
                    self.ui_state.status_message = Some("Could not load your library.".into());
                }
            }

            match xo_data::list_recent_tracks(database, 20) {
                Ok(tracks) => self.ui_state.recent_tracks = tracks,
                Err(error) => {
                    log::error!("Could not load recent XO tracks: {error}");
                }
            }
        }

        fn refresh_sources(&mut self, track_id: &str) {
            let Some(database) = self.database.as_ref() else {
                self.ui_state.sources.clear();
                return;
            };

            match xo_data::list_sources(database, track_id) {
                Ok(sources) => self.ui_state.sources = sources,
                Err(error) => {
                    log::error!("Could not load XO source references: {error}");
                    self.ui_state.status_message = Some("Could not load source references.".into());
                }
            }
        }

        fn save_pending_source(&mut self) {
            let Some(source) = self.ui_state.pending_source.take() else {
                return;
            };
            let track_id = source.track_id.clone();
            let result = self
                .database
                .as_ref()
                .map(|database| xo_data::save_source(database, &source));

            match result {
                Some(Ok(())) => {
                    self.ui_state.new_source_label.clear();
                    self.ui_state.new_source_url.clear();
                    self.ui_state.new_source_provider.clear();
                    self.ui_state.new_source_attribution.clear();
                    self.ui_state.new_source_license = Default::default();
                    self.ui_state.status_message = Some("Source reference saved.".into());
                    self.refresh_sources(&track_id);
                }
                Some(Err(error)) => {
                    log::error!("Could not save XO source reference: {error}");
                    self.ui_state.status_message =
                        Some("This source reference could not be saved.".into());
                }
                None => {
                    self.ui_state.status_message =
                        Some("Local archive storage is unavailable on this device.".into());
                }
            }
        }

        fn delete_pending_source(&mut self) {
            let Some(source_id) = self.ui_state.pending_delete_source_id.take() else {
                return;
            };
            let selected_track_id = self.ui_state.selected_source_track_id.clone();
            let result = self
                .database
                .as_ref()
                .map(|database| xo_data::delete_source(database, &source_id));

            match result {
                Some(Ok(_)) => {
                    self.ui_state.status_message = Some("Source reference removed.".into());
                    if let Some(track_id) = selected_track_id {
                        self.refresh_sources(&track_id);
                    }
                }
                Some(Err(error)) => {
                    log::error!("Could not remove XO source reference: {error}");
                    self.ui_state.status_message =
                        Some("Could not remove this source reference.".into());
                }
                None => {
                    self.ui_state.status_message =
                        Some("Local archive storage is unavailable on this device.".into());
                }
            }
        }

        fn delete_pending_track(&mut self) {
            let Some(track_id) = self.ui_state.pending_delete_track_id.take() else {
                return;
            };

            let result = self
                .database
                .as_ref()
                .map(|database| xo_data::delete_track(database, &track_id));

            match result {
                Some(Ok(_)) => {
                    if self.ui_state.selected_source_track_id.as_deref() == Some(track_id.as_str())
                    {
                        self.ui_state.selected_source_track_id = None;
                        self.ui_state.sources.clear();
                    }
                    if self.ui_state.editing_track_id.as_deref() == Some(track_id.as_str()) {
                        self.ui_state.editing_track_id = None;
                        self.ui_state.new_track_title.clear();
                        self.ui_state.new_track_artist.clear();
                        self.ui_state.new_track_release_title.clear();
                        self.ui_state.new_track_artwork_uri.clear();
                        self.ui_state.new_track_release_kind = Default::default();
                    }
                    self.ui_state.status_message = Some("Track deleted from your library.".into());
                    self.refresh_tracks();
                }
                Some(Err(error)) => {
                    log::error!("Could not delete XO track: {error}");
                    self.ui_state.status_message = Some("Could not delete this track.".into());
                }
                None => {
                    self.ui_state.status_message =
                        Some("Local archive storage is unavailable on this device.".into());
                }
            }
        }

        fn save_pending_track(&mut self) {
            let Some(track) = self.ui_state.pending_track.take() else {
                return;
            };

            let result = self
                .database
                .as_ref()
                .map(|database| xo_data::save_track(database, &track));

            match result {
                Some(Ok(())) => {
                    self.ui_state.new_track_title.clear();
                    self.ui_state.new_track_artist.clear();
                    self.ui_state.new_track_release_title.clear();
                    self.ui_state.new_track_artwork_uri.clear();
                    self.ui_state.new_track_release_kind = Default::default();
                    self.ui_state.editing_track_id = None;
                    self.ui_state.status_message = Some("Track saved to your library.".into());
                    self.refresh_tracks();
                }
                Some(Err(error)) => {
                    log::error!("Could not save XO track: {error}");
                    self.ui_state.status_message = Some("Could not save this track.".into());
                }
                None => {
                    self.ui_state.status_message =
                        Some("Local archive storage is unavailable on this device.".into());
                }
            }
        }
    }

    impl eframe::App for AndroidXoApp {
        fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
            xo_ui::render(ctx, &mut self.ui_state);
            if let Some(track_id) = self.ui_state.pending_source_track_id.take() {
                self.refresh_sources(&track_id);
            }
            self.save_pending_track();
            self.delete_pending_track();
            self.save_pending_source();
            self.delete_pending_source();
        }
    }

    #[no_mangle]
    pub fn android_main(android_app: android_activity::AndroidApp) {
        use log::LevelFilter;

        android_logger::init_once(
            android_logger::Config::default()
                .with_max_level(LevelFilter::Info)
                .with_tag("XO"),
        );

        let app_state = AndroidXoApp::new(android_app.internal_data_path());
        let native_options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_title("XO"),
            renderer: eframe::Renderer::Glow,
            android_app: Some(android_app),
            ..Default::default()
        };

        if let Err(error) = eframe::run_native(
            "XO",
            native_options,
            Box::new(move |_creation_context| Ok(Box::new(app_state))),
        ) {
            log::error!("XO Android host exited: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_starts_with_default_ui_state() {
        let app = XoAppState::default();
        assert_eq!(app.ui_state.selected_tab, xo_ui::LibraryTab::ListenNow);
        assert!(app.ui_state.tracks.is_empty());
    }
}
