#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([800.0, 600.0])
            .with_title("PlyCAD"),
        ..Default::default()
    };

    eframe::run_native(
        "PlyCAD",
        options,
        Box::new(|cc| Ok(Box::new(plycad_app::PlycadApp::new(cc)))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {}
