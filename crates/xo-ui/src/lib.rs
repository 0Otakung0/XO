//! Reusable, themeable XO interface components.

use egui::{Color32, Context, Frame, Margin, RichText, Stroke, TextEdit};
use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};
use xo_core::{MediaSource, ReleaseKind, SourceLicense, Track};

mod artist;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub background: Color32,
    pub surface: Color32,
    pub border: Color32,
    pub primary_text: Color32,
    pub secondary_text: Color32,
    pub accent: Color32,
}

impl Theme {
    pub const APPLE_DARK: Self = Self {
        background: Color32::from_rgb(12, 12, 14),
        surface: Color32::from_rgb(27, 25, 28),
        border: Color32::from_rgb(48, 44, 48),
        primary_text: Color32::from_rgb(248, 248, 250),
        secondary_text: Color32::from_rgb(158, 158, 166),
        accent: Color32::from_rgb(210, 72, 83),
    };
}

impl Default for Theme {
    fn default() -> Self {
        Self::APPLE_DARK
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LibraryTab {
    #[default]
    ListenNow,
    Library,
    Search,
}

#[derive(Debug, Default)]
#[derive(Debug, Clone, Default)]
pub struct ArtistGridTab {
    pub name: String,
    pub slug: String,
}

#[derive(Debug, Clone, Default)]
pub struct ArtistGridTrack {
    pub title: String,
    pub era: String,
    pub track_type: Option<String>,
    pub length: Option<String>,
    pub available_length: Option<String>,
    pub quality: Option<String>,
}

#[derive(Debug, Default)]
pub struct UiState {
    pub selected_tab: LibraryTab,
    pub artistgrid_tabs: Vec<ArtistGridTab>,
    pub artistgrid_selected_tab: String,
    pub artistgrid_tracks: Vec<ArtistGridTrack>,
    pub artistgrid_status: String,
    pub artistgrid_source_url: String,
    pub artistgrid_last_updated: Option<String>,
    pub artistgrid_refresh_requested: bool,
    pub search_query: String,
    pub tracks: Vec<Track>,
    pub recent_tracks: Vec<Track>,
    pub new_track_title: String,
    pub new_track_artist: String,
    pub new_track_release_title: String,
    pub new_track_release_kind: ReleaseKind,
    pub new_track_artwork_uri: String,
    pub pending_track: Option<Track>,
    pub editing_track_id: Option<String>,
    pub delete_confirmation: Option<Track>,
    pub pending_delete_track_id: Option<String>,
    pub status_message: Option<String>,
    pub selected_source_track_id: Option<String>,
    pub pending_source_track_id: Option<String>,
    pub sources: Vec<MediaSource>,
    pub new_source_label: String,
    pub new_source_url: String,
    pub new_source_provider: String,
    pub new_source_license: SourceLicense,
    pub new_source_attribution: String,
    pub pending_source: Option<MediaSource>,
    pub pending_delete_source_id: Option<String>,
}

pub fn render(ctx: &Context, state: &mut UiState) {
    render_with_theme(ctx, state, &Theme::default());
}

pub fn render_with_theme(ctx: &Context, state: &mut UiState, theme: &Theme) {
    ctx.set_visuals(egui::Visuals::dark());

    egui::CentralPanel::default()
        .frame(
            Frame::new()
                .fill(theme.background)
                .inner_margin(Margin::same(20)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("XO").size(13.0).strong().color(theme.accent));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new("PERSONAL MUSIC ARCHIVE")
                            .size(9.0)
                            .color(theme.secondary_text),
                    );
                });
            });

            ui.add_space(24.0);
            ui.horizontal_wrapped(|ui| {
                tab_button(
                    ui,
                    &mut state.selected_tab,
                    LibraryTab::ListenNow,
                    "Listen Now",
                    theme,
                );
                tab_button(
                    ui,
                    &mut state.selected_tab,
                    LibraryTab::Library,
                    "Library",
                    theme,
                );
                tab_button(
                    ui,
                    &mut state.selected_tab,
                    LibraryTab::Search,
                    "Search",
                    theme,
                );
            });
            ui.add_space(20.0);

            egui::ScrollArea::vertical().show(ui, |ui| match state.selected_tab {
                LibraryTab::ListenNow => render_listen_now(ui, state, theme),
                LibraryTab::Library => render_library(ui, state, theme),
                LibraryTab::Search => render_search(ui, state, theme),
            });
        });
}

fn render_listen_now(ui: &mut egui::Ui, state: &mut UiState, theme: &Theme) {
    page_heading(
        ui,
        "Listen Now",
        "Your music universe, in one place.",
        theme,
    );
    ui.add_space(20.0);

    Frame::new()
        .fill(theme.surface)
        .stroke(Stroke::new(1.0_f32, theme.border))
        .corner_radius(egui::CornerRadius::same(18))
        .inner_margin(Margin::same(18))
        .show(ui, |ui| {
            ui.set_min_height(150.0);
            ui.vertical_centered(|ui| {
                ui.add_space(22.0);
                ui.label(RichText::new("XO").size(38.0).strong().color(theme.accent));
                ui.label(
                    RichText::new("THE WEEKND COLLECTION")
                        .size(10.0)
                        .strong()
                        .color(theme.secondary_text),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new("Build your personal archive")
                        .size(14.0)
                        .color(theme.primary_text),
                );
                ui.label(
                    RichText::new(format!("{} tracks in your library", state.tracks.len()))
                        .size(11.0)
                        .color(theme.secondary_text),
                );
            });
        });

    ui.add_space(24.0);
    section_heading(ui, "Recently Added", theme);
    if state.recent_tracks.is_empty() {
        empty_state(
            ui,
            "Your collection will appear here once you add music.",
            theme,
        );
    } else {
        for track in state.recent_tracks.iter().take(3) {
            track_row(ui, track, theme);
        }
    }

    artist::render_artist_collection(ui, state, theme);
}

fn render_library(ui: &mut egui::Ui, state: &mut UiState, theme: &Theme) {
    page_heading(ui, "Library", "Your personal collection.", theme);
    ui.add_space(18.0);

    Frame::new()
        .fill(theme.surface)
        .stroke(Stroke::new(1.0_f32, theme.border))
        .corner_radius(egui::CornerRadius::same(16))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            let form_title = if state.editing_track_id.is_some() {
                "Edit track"
            } else {
                "Add a track"
            };
            ui.label(RichText::new(form_title).strong().color(theme.primary_text));
            ui.add_space(8.0);
            ui.add(
                TextEdit::singleline(&mut state.new_track_title)
                    .hint_text("Track title")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(6.0);
            ui.add(
                TextEdit::singleline(&mut state.new_track_artist)
                    .hint_text("Artist")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(6.0);
            ui.add(
                TextEdit::singleline(&mut state.new_track_release_title)
                    .hint_text("Album / release title (optional)")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(6.0);
            egui::ComboBox::from_label("Release type")
                .selected_text(release_kind_label(state.new_track_release_kind))
                .show_ui(ui, |ui| {
                    for (kind, label) in release_kind_options() {
                        ui.selectable_value(&mut state.new_track_release_kind, kind, label);
                    }
                });
            ui.add_space(6.0);
            ui.add(
                TextEdit::singleline(&mut state.new_track_artwork_uri)
                    .hint_text("Artwork URL (optional)")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let action_label = if state.editing_track_id.is_some() {
                    "Save changes"
                } else {
                    "Add to Library"
                };
                if ui.button(action_label).clicked() {
                    let title = state.new_track_title.trim();
                    let artist = state.new_track_artist.trim();
                    if title.is_empty() || artist.is_empty() {
                        state.status_message = Some("Enter both a title and an artist.".into());
                    } else {
                        let timestamp = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_nanos();
                        let id = state
                            .editing_track_id
                            .clone()
                            .unwrap_or_else(|| format!("local-{timestamp}"));
                        state.pending_track = Some(Track {
                            id,
                            title: title.to_owned(),
                            artist: artist.to_owned(),
                            release_title: {
                                let value = state.new_track_release_title.trim();
                                (!value.is_empty()).then(|| value.to_owned())
                            },
                            release_kind: state.new_track_release_kind,
                            artwork_uri: {
                                let uri = state.new_track_artwork_uri.trim();
                                (!uri.is_empty()).then(|| uri.to_owned())
                            },
                        });
                    }
                }
                if state.editing_track_id.is_some() && ui.button("Cancel").clicked() {
                    state.editing_track_id = None;
                    state.new_track_title.clear();
                    state.new_track_artist.clear();
                    state.new_track_release_title.clear();
                    state.new_track_release_kind = ReleaseKind::Official;
                    state.new_track_artwork_uri.clear();
                    state.status_message = None;
                }
            });
            if let Some(message) = &state.status_message {
                ui.add_space(6.0);
                ui.label(RichText::new(message).size(11.0).color(theme.accent));
            }
        });

    ui.add_space(18.0);
    let mut release_groups: BTreeMap<(String, String), Vec<Track>> = BTreeMap::new();
    for track in state.tracks.iter().cloned() {
        let release = track
            .release_title
            .clone()
            .unwrap_or_else(|| "Singles".to_owned());
        release_groups
            .entry((track.artist.clone(), release))
            .or_default()
            .push(track);
    }
    section_heading(ui, "Albums & Releases", theme);
    if release_groups.is_empty() {
        empty_state(
            ui,
            "Add an album or release title to group tracks here.",
            theme,
        );
    } else {
        for ((artist, release), tracks) in &release_groups {
            section_heading(ui, &format!("{release} · {artist}"), theme);
            for track in tracks {
                track_row(ui, track, theme);
            }
        }
    }

    ui.add_space(18.0);
    section_heading(ui, &format!("All Tracks · {}", state.tracks.len()), theme);
    if state.tracks.is_empty() {
        empty_state(
            ui,
            "Your library is empty. Add your first track above.",
            theme,
        );
    } else {
        for track in state.tracks.clone() {
            let (edit_clicked, delete_clicked, sources_clicked) =
                track_row_with_actions(ui, &track, theme);
            if edit_clicked {
                state.editing_track_id = Some(track.id.clone());
                state.new_track_title = track.title.clone();
                state.new_track_artist = track.artist.clone();
                state.new_track_release_title = track.release_title.clone().unwrap_or_default();
                state.new_track_release_kind = track.release_kind;
                state.new_track_artwork_uri = track.artwork_uri.clone().unwrap_or_default();
                state.status_message = None;
            }
            if delete_clicked {
                state.delete_confirmation = Some(track.clone());
            }
            if sources_clicked {
                state.selected_source_track_id = Some(track.id.clone());
                state.pending_source_track_id = Some(track.id.clone());
                state.sources.clear();
                state.status_message = None;
            }
        }
    }

    if let Some(track_id) = state.selected_source_track_id.clone() {
        render_source_manager(ui, state, &track_id, theme);
    }

    if let Some(track) = state.delete_confirmation.clone() {
        ui.add_space(12.0);
        Frame::new()
            .fill(theme.surface)
            .stroke(Stroke::new(1.0_f32, theme.border))
            .corner_radius(egui::CornerRadius::same(12))
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.label(RichText::new(format!("Delete {}?", track.title)).strong());
                ui.label(
                    "This removes the track and its saved source references from this device.",
                );
                ui.horizontal(|ui| {
                    if ui.button("Keep track").clicked() {
                        state.delete_confirmation = None;
                    }
                    if ui.button("Delete permanently").clicked() {
                        state.pending_delete_track_id = Some(track.id.clone());
                        state.delete_confirmation = None;
                    }
                });
            });
    }
}

fn render_search(ui: &mut egui::Ui, state: &mut UiState, theme: &Theme) {
    page_heading(ui, "Search", "Find tracks in your archive.", theme);
    ui.add_space(14.0);
    ui.add(
        TextEdit::singleline(&mut state.search_query)
            .hint_text("Search titles or artists")
            .desired_width(f32::INFINITY),
    );
    ui.add_space(12.0);

    let query = state.search_query.trim().to_lowercase();
    let matches: Vec<&Track> = state
        .tracks
        .iter()
        .filter(|track| {
            query.is_empty()
                || track.title.to_lowercase().contains(&query)
                || track.artist.to_lowercase().contains(&query)
                || track
                    .release_title
                    .as_deref()
                    .is_some_and(|release| release.to_lowercase().contains(&query))
        })
        .collect();

    if matches.is_empty() {
        empty_state(ui, "No matching tracks found.", theme);
    } else {
        for track in matches {
            track_row(ui, track, theme);
        }
    }
}

fn release_kind_label(kind: ReleaseKind) -> &'static str {
    match kind {
        ReleaseKind::Official => "Official release",
        ReleaseKind::ArtistAuthorizedDemo => "Artist-authorized demo",
        ReleaseKind::LivePerformance => "Live performance",
        ReleaseKind::Remix => "Remix",
        ReleaseKind::Interview => "Interview",
        ReleaseKind::Preview => "Preview",
        ReleaseKind::OtherAuthorized => "Other authorized media",
    }
}

fn release_kind_options() -> [(ReleaseKind, &'static str); 7] {
    [
        (ReleaseKind::Official, "Official release"),
        (ReleaseKind::ArtistAuthorizedDemo, "Artist-authorized demo"),
        (ReleaseKind::LivePerformance, "Live performance"),
        (ReleaseKind::Remix, "Remix"),
        (ReleaseKind::Interview, "Interview"),
        (ReleaseKind::Preview, "Preview"),
        (ReleaseKind::OtherAuthorized, "Other authorized media"),
    ]
}

fn page_heading(ui: &mut egui::Ui, title: &str, subtitle: &str, theme: &Theme) {
    ui.label(
        RichText::new(title)
            .size(32.0)
            .strong()
            .color(theme.primary_text),
    );
    ui.label(
        RichText::new(subtitle)
            .size(13.0)
            .color(theme.secondary_text),
    );
}

fn section_heading(ui: &mut egui::Ui, title: &str, theme: &Theme) {
    ui.label(
        RichText::new(title)
            .size(19.0)
            .strong()
            .color(theme.primary_text),
    );
    ui.add_space(8.0);
}

fn empty_state(ui: &mut egui::Ui, message: &str, theme: &Theme) {
    Frame::new()
        .fill(theme.surface)
        .stroke(Stroke::new(1.0_f32, theme.border))
        .corner_radius(egui::CornerRadius::same(14))
        .inner_margin(Margin::same(18))
        .show(ui, |ui| {
            ui.label(
                RichText::new(message)
                    .size(12.0)
                    .color(theme.secondary_text),
            );
        });
}

fn track_row(ui: &mut egui::Ui, track: &Track, theme: &Theme) {
    Frame::new()
        .fill(theme.surface)
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                Frame::new()
                    .fill(theme.border)
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(Margin::same(9))
                    .show(ui, |ui| {
                        ui.label(RichText::new("♪").size(18.0).color(theme.accent));
                    });
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(&track.title)
                            .strong()
                            .color(theme.primary_text),
                    );
                    ui.label(
                        RichText::new(&track.artist)
                            .size(11.0)
                            .color(theme.secondary_text),
                    );
                    if let Some(release_title) = &track.release_title {
                        ui.label(
                            RichText::new(release_title)
                                .size(10.0)
                                .color(theme.secondary_text),
                        );
                    }
                });
            });
        });
    ui.add_space(6.0);
}

fn track_row_with_actions(ui: &mut egui::Ui, track: &Track, theme: &Theme) -> (bool, bool, bool) {
    let mut edit_clicked = false;
    let mut delete_clicked = false;
    let mut sources_clicked = false;
    Frame::new()
        .fill(theme.surface)
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                Frame::new()
                    .fill(theme.border)
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(Margin::same(9))
                    .show(ui, |ui| {
                        ui.label(RichText::new("♪").size(18.0).color(theme.accent));
                    });
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(&track.title)
                            .strong()
                            .color(theme.primary_text),
                    );
                    ui.label(
                        RichText::new(&track.artist)
                            .size(11.0)
                            .color(theme.secondary_text),
                    );
                    if let Some(release_title) = &track.release_title {
                        ui.label(
                            RichText::new(release_title)
                                .size(10.0)
                                .color(theme.secondary_text),
                        );
                    }
                    ui.label(
                        RichText::new(release_kind_label(track.release_kind))
                            .size(10.0)
                            .color(theme.secondary_text),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    delete_clicked = ui.small_button("Delete").clicked();
                    edit_clicked = ui.small_button("Edit").clicked();
                    sources_clicked = ui.small_button("Sources").clicked();
                });
            });
        });
    ui.add_space(6.0);
    (edit_clicked, delete_clicked, sources_clicked)
}

fn render_source_manager(ui: &mut egui::Ui, state: &mut UiState, track_id: &str, theme: &Theme) {
    let track_name = state
        .tracks
        .iter()
        .find(|track| track.id == track_id)
        .map(|track| track.title.clone())
        .unwrap_or_else(|| "Selected track".to_owned());

    ui.add_space(16.0);
    Frame::new()
        .fill(theme.surface)
        .stroke(Stroke::new(1.0_f32, theme.border))
        .corner_radius(egui::CornerRadius::same(14))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Source references")
                            .strong()
                            .color(theme.primary_text),
                    );
                    ui.label(
                        RichText::new(track_name)
                            .size(11.0)
                            .color(theme.secondary_text),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Close").clicked() {
                        state.selected_source_track_id = None;
                        state.sources.clear();
                    }
                });
            });
            ui.add_space(10.0);

            if state.sources.is_empty() {
                ui.label(
                    RichText::new("No saved references for this track yet.")
                        .size(11.0)
                        .color(theme.secondary_text),
                );
            } else {
                for source in state.sources.clone() {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(&source.label)
                                    .strong()
                                    .color(theme.primary_text),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "{} · {}",
                                    source.provider,
                                    source_license_label(source.license)
                                ))
                                .size(10.0)
                                .color(theme.secondary_text),
                            );
                            ui.hyperlink_to("Open source", &source.url);
                            if let Some(attribution) = &source.attribution {
                                ui.label(
                                    RichText::new(format!("Credit: {attribution}"))
                                        .size(10.0)
                                        .color(theme.secondary_text),
                                );
                            }
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Remove").clicked() {
                                state.pending_delete_source_id = Some(source.id.clone());
                            }
                        });
                    });
                    ui.separator();
                }
            }

            ui.add_space(8.0);
            ui.label(
                RichText::new("Add a source link")
                    .strong()
                    .color(theme.primary_text),
            );
            ui.add(
                TextEdit::singleline(&mut state.new_source_label)
                    .hint_text("Source name")
                    .desired_width(f32::INFINITY),
            );
            ui.add(
                TextEdit::singleline(&mut state.new_source_provider)
                    .hint_text("Provider (e.g. official artist site)")
                    .desired_width(f32::INFINITY),
            );
            ui.add(
                TextEdit::singleline(&mut state.new_source_url)
                    .hint_text("HTTPS URL")
                    .desired_width(f32::INFINITY),
            );
            egui::ComboBox::from_label("Rights basis")
                .selected_text(source_license_label(state.new_source_license))
                .show_ui(ui, |ui| {
                    for (license, label) in source_license_options() {
                        ui.selectable_value(&mut state.new_source_license, license, label);
                    }
                });
            ui.add(
                TextEdit::singleline(&mut state.new_source_attribution)
                    .hint_text("Attribution (optional)")
                    .desired_width(f32::INFINITY),
            );
            if ui.button("Save source reference").clicked() {
                if state.new_source_label.trim().is_empty()
                    || state.new_source_provider.trim().is_empty()
                    || state.new_source_url.trim().is_empty()
                {
                    state.status_message =
                        Some("Enter a source name, provider, and HTTPS URL.".into());
                } else if !state.new_source_url.trim().starts_with("https://") {
                    state.status_message = Some("Source links must use HTTPS.".into());
                } else {
                    let timestamp = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_nanos();
                    state.pending_source = Some(MediaSource {
                        id: format!("source-{timestamp}"),
                        track_id: track_id.to_owned(),
                        label: state.new_source_label.trim().to_owned(),
                        url: state.new_source_url.trim().to_owned(),
                        provider: state.new_source_provider.trim().to_owned(),
                        license: state.new_source_license,
                        attribution: {
                            let value = state.new_source_attribution.trim();
                            (!value.is_empty()).then(|| value.to_owned())
                        },
                    });
                }
            }
        });
}

fn source_license_label(license: SourceLicense) -> &'static str {
    match license {
        SourceLicense::Unverified => "Unverified — review rights",
        SourceLicense::Official => "Official",
        SourceLicense::ArtistAuthorized => "Artist authorized",
        SourceLicense::PublicDomain => "Public domain",
        SourceLicense::CreativeCommons => "Creative Commons",
        SourceLicense::PermissionGranted => "Permission granted",
    }
}

fn source_license_options() -> [(SourceLicense, &'static str); 6] {
    [
        (SourceLicense::Unverified, "Unverified — review rights"),
        (SourceLicense::Official, "Official"),
        (SourceLicense::ArtistAuthorized, "Artist authorized"),
        (SourceLicense::PublicDomain, "Public domain"),
        (SourceLicense::CreativeCommons, "Creative Commons"),
        (SourceLicense::PermissionGranted, "Permission granted"),
    ]
}

fn tab_button(
    ui: &mut egui::Ui,
    selected: &mut LibraryTab,
    tab: LibraryTab,
    label: &str,
    theme: &Theme,
) {
    let active = *selected == tab;
    let color = if active {
        theme.primary_text
    } else {
        theme.secondary_text
    };
    if ui
        .selectable_label(active, RichText::new(label).color(color))
        .clicked()
    {
        *selected = tab;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_listen_now() {
        assert_eq!(UiState::default().selected_tab, LibraryTab::ListenNow);
    }

    #[test]
    fn release_kind_options_cover_every_domain_variant() {
        assert_eq!(release_kind_options().len(), 7);
        for (kind, label) in release_kind_options() {
            assert!(!label.is_empty());
            assert!(!release_kind_label(kind).is_empty());
        }
    }

    #[test]
    fn source_rights_options_include_an_unverified_default() {
        assert_eq!(
            UiState::default().new_source_license,
            SourceLicense::Unverified
        );
        assert_eq!(source_license_options().len(), 6);
        assert_eq!(
            source_license_label(SourceLicense::Unverified),
            "Unverified — review rights"
        );
    }

    #[test]
    fn dark_theme_tokens_are_available_for_overrides() {
        let mut custom = Theme::default();
        custom.accent = Color32::from_rgb(90, 120, 240);
        assert_ne!(custom.accent, Theme::APPLE_DARK.accent);
    }

    #[test]
    fn empty_archive_starts_without_pending_track() {
        let state = UiState::default();
        assert!(state.tracks.is_empty());
        assert!(state.recent_tracks.is_empty());
        assert!(state.pending_track.is_none());
        assert!(state.pending_delete_track_id.is_none());
        assert!(state.delete_confirmation.is_none());
        assert!(state.sources.is_empty());
        assert!(state.pending_source.is_none());
        assert!(state.pending_delete_source_id.is_none());
    }
}
