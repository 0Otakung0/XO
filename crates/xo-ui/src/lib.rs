//! Reusable, themeable XO interface components.

use egui::{Color32, Context, Frame, Margin, RichText, Stroke};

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
    let visuals = egui::Visuals::dark();
    ctx.set_visuals(visuals);

    egui::CentralPanel::default()
        .frame(Frame::new().fill(Color32::from_rgb(12, 12, 14)).inner_margin(Margin::same(20)))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("XO").size(13.0).strong().color(Color32::from_rgb(210, 72, 83)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new("PERSONAL MUSIC ARCHIVE").size(9.0).color(Color32::GRAY));
                });
            });

            ui.add_space(28.0);
            ui.label(RichText::new("Listen Now").size(32.0).strong().color(Color32::WHITE));
            ui.label(RichText::new("Your music universe, in one place.").size(13.0).color(Color32::GRAY));
            ui.add_space(22.0);

            Frame::new()
                .fill(Color32::from_rgb(27, 25, 28))
                .stroke(Stroke::new(1.0, Color32::from_rgb(48, 44, 48)))
                .corner_radius(egui::CornerRadius::same(18))
                .inner_margin(Margin::same(18))
                .show(ui, |ui| {
                    ui.set_min_height(150.0);
                    ui.vertical_centered(|ui| {
                        ui.add_space(22.0);
                        ui.label(RichText::new("XO").size(38.0).strong().color(Color32::from_rgb(210, 72, 83)));
                        ui.label(RichText::new("THE WEEKND COLLECTION").size(10.0).strong().color(Color32::LIGHT_GRAY));
                        ui.add_space(8.0);
                        ui.label(RichText::new("Build your personal archive").size(14.0).color(Color32::WHITE));
                    });
                });

            ui.add_space(24.0);
            ui.label(RichText::new("Browse").size(20.0).strong());
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                tab_button(ui, &mut state.selected_tab, LibraryTab::ListenNow, "Listen Now");
                tab_button(ui, &mut state.selected_tab, LibraryTab::Library, "Library");
                tab_button(ui, &mut state.selected_tab, LibraryTab::Search, "Search");
            });

            if state.selected_tab == LibraryTab::Search {
                ui.add_space(14.0);
                ui.text_edit_singleline(&mut state.search_query);
            }
        });
}

fn tab_button(ui: &mut egui::Ui, selected: &mut LibraryTab, tab: LibraryTab, label: &str) {
    let active = *selected == tab;
    let text = if active {
        RichText::new(label).strong().color(Color32::WHITE)
    } else {
        RichText::new(label).color(Color32::GRAY)
    };
    if ui.selectable_label(active, text).clicked() {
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
}
