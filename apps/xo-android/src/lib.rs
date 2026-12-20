//! Android entry point and eframe host for XO.

use eframe::egui;
use xo_ui::UiState;

#[derive(Default)]
pub struct XoApp {
    ui_state: UiState,
}

impl eframe::App for XoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        xo_ui::render(ctx, &mut self.ui_state);
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(android_app: android_activity::AndroidApp) {
    use log::LevelFilter;

    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(LevelFilter::Info)
            .with_tag("XO"),
    );

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("XO"),
        renderer: eframe::Renderer::Glow,
        android_app: Some(android_app),
        ..Default::default()
    };

    if let Err(error) = eframe::run_native(
        "XO",
        native_options,
        Box::new(|_creation_context| Ok(Box::<XoApp>::default())),
    ) {
        log::error!("XO Android host exited: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_starts_with_default_ui_state() {
        let app = XoApp::default();
        assert_eq!(
            app.ui_state.selected_tab,
            xo_ui::LibraryTab::ListenNow
        );
    }
}
