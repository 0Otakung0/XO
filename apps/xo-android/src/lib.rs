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
    use rusqlite::Connection;
    use std::path::PathBuf;

    struct AndroidXoApp {
        ui_state: UiState,
        database: Option<Connection>,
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
                    self.ui_state.status_message = Some("Track added to your library.".into());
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
            self.save_pending_track();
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
