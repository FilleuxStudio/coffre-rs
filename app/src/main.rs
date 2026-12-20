#![windows_subsystem = "windows"]

mod app;
mod icons;
mod login_view;
mod theme;
mod vault_view;
mod widgets;

use coffre_core::container::Container;
use eframe::egui;

fn window_icon() -> egui::IconData {
    let img = image::load_from_memory(include_bytes!("../../assets/icon.png"))
        .expect("icône intégrée invalide")
        .to_rgba8();
    let (width, height) = img.dimensions();
    egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    }
}

fn main() -> eframe::Result<()> {
    // Le chemin de l'executable est memorise ici, une seule fois.
    let container = match Container::current_exe() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Impossible de localiser l'exécutable : {e}");
            return Ok(());
        }
    };
    container.cleanup();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Coffre")
            .with_inner_size([1060.0, 640.0])
            .with_min_inner_size([780.0, 480.0])
            .with_icon(window_icon()),
        ..Default::default()
    };
    eframe::run_native(
        "Coffre",
        options,
        Box::new(move |cc| Ok(Box::new(app::CoffreApp::new(cc, container)))),
    )
}
