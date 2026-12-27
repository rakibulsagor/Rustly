use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([380.0, 820.0])
            .with_min_inner_size([320.0, 600.0])
            .with_title("Rustly"),
        ..Default::default()
    };
    eframe::run_native(
        "Rustly",
        options,
        Box::new(|cc| Ok(Box::new(rustly::ui::RustlyApp::new(cc)))),
    )
}
