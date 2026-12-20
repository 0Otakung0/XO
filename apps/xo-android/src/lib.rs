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
    use std::sync::mpsc::{self, Receiver, TryRecvError};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use xo_artistgrid::ArtistGridSnapshot;

    struct AndroidXoApp {
        ui_state: UiState,
        database: Option<xo_data::Database>,
        artistgrid_receiver: Option<Receiver<Result<ArtistGridSnapshot, String>>>,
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
                artistgrid_receiver: None,
            };
            app.refresh_tracks();
            app.load_artistgrid_cache();
            app
        }

        fn load_artistgrid_cache(&mut self) {
            let Some(database) = self.database.as_ref() else {
                return;
            };
            match xo_data::load_external_cache(database, "artistgrid", "the-weeknd") {
                Ok(Some(cached)) => match xo_artistgrid::decode_snapshot(&cached.payload) {
                    Ok(snapshot) => {
                        self.apply_artistgrid_snapshot(snapshot);
                        self.ui_state.artistgrid_status =
                            "Showing the last saved ArtistGrid snapshot (offline cache).".into();
                    }
                    Err(error) => {
                        log::warn!("Could not decode cached ArtistGrid metadata: {error}");
                    }
                },
                Ok(None) => {}
                Err(error) => log::warn!("Could not read ArtistGrid cache: {error}"),
            }
        }

        fn apply_artistgrid_snapshot(&mut self, snapshot: ArtistGridSnapshot) {
            self.ui_state.artistgrid_tabs = snapshot
                .tabs
                .iter()
                .map(|tab| xo_ui::ArtistGridTab {
                    name: tab.name.clone(),
                    slug: tab.slug.clone(),
                })
                .collect();
            self.ui_state.artistgrid_selected_tab = snapshot.tab_slug;
            self.ui_state.artistgrid_tracks = snapshot
                .tracks
                .iter()
                .map(|track| xo_ui::ArtistGridTrack {
                    title: track.title.clone(),
                    era: track.era.clone(),
                    track_type: track.track_type.clone(),
                    length: track.length.clone(),
                    available_length: track.available_length.clone(),
                    quality: track.quality.clone(),
                })
                .collect();
            self.ui_state.artistgrid_source_url = snapshot.tracker_url;
            self.ui_state.artistgrid_last_updated = snapshot
                .last_updated_unix
                .map(|value| format!("Unix timestamp {value}"));
            self.ui_state.artistgrid_status = format!(
                "Loaded {} metadata entries.",
                self.ui_state.artistgrid_tracks.len()
            );
        }

        fn start_artistgrid_refresh(&mut self, ctx: &egui::Context) {
            if self.artistgrid_receiver.is_some() {
                self.ui_state.artistgrid_status = "ArtistGrid refresh is already running.".into();
                return;
            }
            let selected_tab = self.ui_state.artistgrid_selected_tab.clone();
            let (sender, receiver) = mpsc::channel();
            self.artistgrid_receiver = Some(receiver);
            self.ui_state.artistgrid_status = "Connecting to ArtistGrid…".into();
            std::thread::spawn(move || {
                let result = xo_artistgrid::fetch_weeknd_tracker(if selected_tab.is_empty() {
                    None
                } else {
                    Some(selected_tab.as_str())
                })
                .map_err(|error| error.to_string());
                let _ = sender.send(result);
            });
            ctx.request_repaint_after(Duration::from_millis(250));
        }

        fn poll_artistgrid_refresh(&mut self, ctx: &egui::Context) {
            let received = if let Some(receiver) = self.artistgrid_receiver.as_ref() {
                match receiver.try_recv() {
                    Ok(result) => Some(result),
                    Err(TryRecvError::Empty) => {
                        ctx.request_repaint_after(Duration::from_millis(250));
                        None
                    }
                    Err(TryRecvError::Disconnected) => {
                        Some(Err("ArtistGrid request ended unexpectedly.".into()))
                    }
                }
            } else {
                None
            };

            if let Some(result) = received {
                self.artistgrid_receiver = None;
                match result {
                    Ok(snapshot) => {
                        if let Ok(payload) = xo_artistgrid::encode_snapshot(&snapshot) {
                            if let Some(database) = self.database.as_ref() {
                                let fetched_at = SystemTime::now()
                                    .duration_since(UNIX_EPOCH)
                                    .unwrap_or_default()
                                    .as_secs()
                                    as i64;
                                if let Err(error) = xo_data::save_external_cache(
                                    database,
                                    "artistgrid",
                                    "the-weeknd",
                                    &payload,
                                    fetched_at,
                                ) {
                                    log::warn!("Could not cache ArtistGrid metadata: {error}");
                                }
                            }
                        }
                        self.apply_artistgrid_snapshot(snapshot);
                    }
                    Err(error) => {
                        log::warn!("ArtistGrid refresh failed: {error}");
                        self.ui_state.artistgrid_status =
                            format!("Could not refresh ArtistGrid: {error}");
                    }
                }
            }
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
            if self.ui_state.artistgrid_refresh_requested {
                self.ui_state.artistgrid_refresh_requested = false;
                self.start_artistgrid_refresh(ctx);
            }
            self.poll_artistgrid_refresh(ctx);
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
