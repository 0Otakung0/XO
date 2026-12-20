//! ArtistGrid metadata panel for The Weeknd.
//! The panel displays tracker metadata only and never exposes playable media URLs.

use egui::{Color32, Frame, Margin, RichText, Stroke};

use crate::{ArtistGridTrack, Theme, UiState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Release {
    title: &'static str,
    year: u16,
    kind: &'static str,
}

const RELEASES: &[Release] = &[
    Release {
        title: "House of Balloons",
        year: 2011,
        kind: "Mixtape",
    },
    Release {
        title: "Thursday",
        year: 2011,
        kind: "Mixtape",
    },
    Release {
        title: "Echoes of Silence",
        year: 2011,
        kind: "Mixtape",
    },
    Release {
        title: "Trilogy",
        year: 2012,
        kind: "Compilation",
    },
    Release {
        title: "Kiss Land",
        year: 2013,
        kind: "Studio album",
    },
    Release {
        title: "Beauty Behind the Madness",
        year: 2015,
        kind: "Studio album",
    },
    Release {
        title: "Starboy",
        year: 2016,
        kind: "Studio album",
    },
    Release {
        title: "My Dear Melancholy,",
        year: 2018,
        kind: "EP",
    },
    Release {
        title: "After Hours",
        year: 2020,
        kind: "Studio album",
    },
    Release {
        title: "Dawn FM",
        year: 2022,
        kind: "Studio album",
    },
    Release {
        title: "Hurry Up Tomorrow",
        year: 2025,
        kind: "Studio album",
    },
];

pub fn render_artist_collection(ui: &mut egui::Ui, state: &mut UiState, theme: &Theme) {
    ui.add_space(22.0);
    ui.label(
        RichText::new("THE WEEKND")
            .size(10.0)
            .strong()
            .color(theme.accent),
    );
    ui.label(
        RichText::new("Artist collection")
            .size(25.0)
            .strong()
            .color(theme.primary_text),
    );
    ui.label(
        RichText::new("Official releases and ArtistGrid metadata")
            .size(12.0)
            .color(theme.secondary_text),
    );
    ui.add_space(12.0);

    Frame::new()
        .fill(theme.surface)
        .stroke(Stroke::new(1.0_f32, theme.border))
        .corner_radius(egui::CornerRadius::same(14))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.hyperlink_to(
                    RichText::new("Apple Music").color(theme.primary_text),
                    "https://music.apple.com/us/artist/the-weeknd/479756766",
                );
                ui.label(RichText::new("·").color(theme.secondary_text));
                ui.hyperlink_to(
                    RichText::new("MusicBrainz").color(theme.primary_text),
                    "https://musicbrainz.org/artist/c8b03190-306c-4120-bb0b-6f2ebfc06ea9",
                );
                ui.label(RichText::new("·").color(theme.secondary_text));
                let source = if state.artistgrid_source_url.is_empty() {
                    "https://artistgrid.cx/"
                } else {
                    state.artistgrid_source_url.as_str()
                };
                ui.hyperlink_to(
                    RichText::new("ArtistGrid source").color(theme.primary_text),
                    source,
                );
            });
            ui.add_space(8.0);
            ui.label(
                RichText::new(
                    "ArtistGrid connection · metadata only · no audio or media links are imported",
                )
                .size(10.0)
                .color(theme.secondary_text),
            );
        });

    ui.add_space(14.0);
    section_heading(ui, "ArtistGrid tracker", theme);
    ui.add_space(8.0);

    ui.horizontal_wrapped(|ui| {
        if !state.artistgrid_tabs.is_empty() {
            let mut selected = state.artistgrid_selected_tab.clone();
            egui::ComboBox::from_label("Tracker tab")
                .selected_text(
                    state
                        .artistgrid_tabs
                        .iter()
                        .find(|tab| tab.slug == state.artistgrid_selected_tab)
                        .map(|tab| tab.name.as_str())
                        .unwrap_or("Select tab"),
                )
                .show_ui(ui, |ui| {
                    for tab in &state.artistgrid_tabs {
                        ui.selectable_value(&mut selected, tab.slug.clone(), &tab.name);
                    }
                });
            if selected != state.artistgrid_selected_tab {
                state.artistgrid_selected_tab = selected;
                state.artistgrid_refresh_requested = true;
            }
        }
        if ui
            .button(if state.artistgrid_tracks.is_empty() {
                "Connect ArtistGrid"
            } else {
                "Refresh"
            })
            .clicked()
        {
            state.artistgrid_refresh_requested = true;
        }
    });

    if !state.artistgrid_status.is_empty() {
        ui.label(
            RichText::new(&state.artistgrid_status)
                .size(11.0)
                .color(theme.secondary_text),
        );
    }

    if let Some(updated) = state.artistgrid_last_updated.as_deref() {
        ui.label(
            RichText::new(format!("Tracker updated: {updated}"))
                .size(10.0)
                .color(theme.secondary_text),
        );
    }

    if state.artistgrid_tracks.is_empty() {
        Frame::new()
            .fill(theme.surface)
            .corner_radius(egui::CornerRadius::same(12))
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Connect to load the latest tracker metadata.")
                        .color(theme.primary_text),
                );
                ui.label(
                    RichText::new("The connection runs in the background. Your last cached snapshot remains available offline.")
                        .size(10.0)
                        .color(theme.secondary_text),
                );
            });
    } else {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("{} entries", state.artistgrid_tracks.len()))
                    .strong()
                    .color(theme.primary_text),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new("ArtistGrid · read-only")
                        .size(10.0)
                        .color(theme.secondary_text),
                );
            });
        });
        ui.add_space(6.0);
        for track in state.artistgrid_tracks.iter().take(120) {
            tracker_track_row(ui, track, theme);
        }
        if state.artistgrid_tracks.len() > 120 {
            ui.label(
                RichText::new(format!(
                    "Showing 120 of {} entries to keep the mobile view responsive.",
                    state.artistgrid_tracks.len()
                ))
                .size(10.0)
                .color(theme.secondary_text),
            );
        }
    }

    ui.add_space(22.0);
    section_heading(ui, "Official releases", theme);
    ui.label(
        RichText::new("Released albums, mixtapes and EPs")
            .size(11.0)
            .color(theme.secondary_text),
    );
    ui.add_space(8.0);
    for release in RELEASES {
        Frame::new()
            .fill(theme.surface)
            .corner_radius(egui::CornerRadius::same(10))
            .inner_margin(Margin::same(11))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    Frame::new()
                        .fill(Color32::from_rgb(47, 32, 39))
                        .corner_radius(egui::CornerRadius::same(7))
                        .inner_margin(Margin::same(9))
                        .show(ui, |ui| {
                            ui.label(RichText::new("♪").size(17.0).color(theme.accent));
                        });
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(release.title)
                                .strong()
                                .color(theme.primary_text),
                        );
                        ui.label(
                            RichText::new(format!("{} · {}", release.year, release.kind))
                                .size(10.0)
                                .color(theme.secondary_text),
                        );
                    });
                });
            });
        ui.add_space(5.0);
    }
}

fn tracker_track_row(ui: &mut egui::Ui, track: &ArtistGridTrack, theme: &Theme) {
    Frame::new()
        .fill(theme.surface)
        .corner_radius(egui::CornerRadius::same(9))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(&track.title)
                            .strong()
                            .color(theme.primary_text),
                    );
                    let mut details = vec![track.era.as_str()];
                    if let Some(kind) = track.track_type.as_deref() {
                        details.push(kind);
                    }
                    if let Some(length) = track.length.as_deref() {
                        details.push(length);
                    }
                    ui.label(
                        RichText::new(details.join(" · "))
                            .size(10.0)
                            .color(theme.secondary_text),
                    );
                    if let Some(quality) = track.quality.as_deref() {
                        ui.label(
                            RichText::new(format!("Quality: {quality}"))
                                .size(9.0)
                                .color(theme.secondary_text),
                        );
                    }
                });
            });
        });
    ui.add_space(4.0);
}

fn section_heading(ui: &mut egui::Ui, title: &str, theme: &Theme) {
    ui.label(
        RichText::new(title)
            .size(15.0)
            .strong()
            .color(theme.primary_text),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn official_catalogue_contains_key_releases() {
        assert!(RELEASES.iter().any(|release| release.title == "Kiss Land"));
        assert!(RELEASES
            .iter()
            .any(|release| release.title == "After Hours"));
        assert!(RELEASES
            .iter()
            .any(|release| release.title == "Hurry Up Tomorrow"));
    }

    #[test]
    fn official_catalogue_has_valid_years_and_labels() {
        assert!(RELEASES
            .iter()
            .all(|release| (2011..=2025).contains(&release.year) && !release.kind.is_empty()));
    }
}
