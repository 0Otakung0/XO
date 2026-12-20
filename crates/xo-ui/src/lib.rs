//! Reusable, themeable XO interface components.

use egui::{Color32, Context, Frame, Margin, RichText, Stroke};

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
pub struct UiState {
    pub selected_tab: LibraryTab,
    pub search_query: String,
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

            ui.add_space(28.0);
            ui.label(
                RichText::new("Listen Now")
                    .size(32.0)
                    .strong()
                    .color(theme.primary_text),
            );
            ui.label(
                RichText::new("Your music universe, in one place.")
                    .size(13.0)
                    .color(theme.secondary_text),
            );
            ui.add_space(22.0);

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
                    });
                });

            ui.add_space(24.0);
            ui.label(
                RichText::new("Browse")
                    .size(20.0)
                    .strong()
                    .color(theme.primary_text),
            );
            ui.add_space(8.0);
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

            if state.selected_tab == LibraryTab::Search {
                ui.add_space(14.0);
                ui.text_edit_singleline(&mut state.search_query);
            }
        });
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
    fn dark_theme_tokens_are_available_for_overrides() {
        let mut custom = Theme::default();
        custom.accent = Color32::from_rgb(90, 120, 240);
        assert_ne!(custom.accent, Theme::APPLE_DARK.accent);
    }
}
