// Desktop entry point (Linux / Windows / macOS).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn main() -> eframe::Result {
    // Dev aid: SCALIFY_SIZE=400x860 opens a phone-sized window to test the mobile layout.
    let size = std::env::var("SCALIFY_SIZE")
        .ok()
        .and_then(|s| {
            let (w, h) = s.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        })
        .unwrap_or([1280.0, 800.0]);
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Scalify")
            .with_inner_size(size)
            .with_min_inner_size([360.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Scalify",
        options,
        Box::new(|cc| Ok(Box::new(scalify_app::ScalifyApp::new(cc)))),
    )
}

#[cfg(any(target_arch = "wasm32", target_os = "android"))]
fn main() {}
