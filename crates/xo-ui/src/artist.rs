//! Curated official-release reference for The Weeknd.
//! This view intentionally excludes unreleased/leaked tracker entries.

use egui::{Color32, Frame, Margin, RichText, Stroke};

use crate::Theme;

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

pub fn render_artist_collection(ui: &mut egui::Ui, theme: &Theme) {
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
        RichText::new("Officially released albums, mixtapes and EPs")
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
            });
            ui.add_space(8.0);
            ui.label(
                RichText::new("Reference view only · no audio is downloaded or mirrored.")
                    .size(10.0)
                    .color(theme.secondary_text),
            );
        });

    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("{} releases", RELEASES.len()))
                .strong()
                .color(theme.primary_text),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new("2011 — 2025")
                    .size(10.0)
                    .color(theme.secondary_text),
            );
        });
    });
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

    ui.add_space(8.0);
    ui.label(
        RichText::new(
            "This catalogue lists released works only. It does not reproduce unreleased tracker entries.",
        )
        .size(10.0)
        .color(theme.secondary_text),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn artist_catalogue_contains_known_official_releases() {
        assert!(RELEASES.iter().any(|release| release.title == "Kiss Land"));
        assert!(RELEASES
            .iter()
            .any(|release| release.title == "After Hours"));
        assert!(RELEASES
            .iter()
            .any(|release| release.title == "Hurry Up Tomorrow"));
    }

    #[test]
    fn artist_catalogue_has_valid_years_and_labels() {
        assert!(RELEASES
            .iter()
            .all(|release| { (2011..=2025).contains(&release.year) && !release.kind.is_empty() }));
    }
}
