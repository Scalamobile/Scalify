//! Scalify: one shared UI for desktop, web (wasm) and Android.

mod app;
mod data;
mod icons;
mod theme;

pub use app::ScalifyApp;

// ---------- Android ----------
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    if let Err(e) = eframe::run_native(
        "Scalify",
        options,
        Box::new(|cc| Ok(Box::new(ScalifyApp::new(cc)))),
    ) {
        log::error!("Scalify failed: {e}");
    }
}

// ---------- Web ----------
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start_web() {
    use wasm_bindgen::JsCast as _;
    eframe::WebLogger::init(log::LevelFilter::Info).ok();

    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window().expect("no window").document().expect("no document");
        let canvas = document
            .get_element_by_id("scalify_canvas")
            .expect("missing #scalify_canvas")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("#scalify_canvas is not a canvas");

        let result = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(Box::new(ScalifyApp::new(cc)))),
            )
            .await;

        if let Some(loading) = document.get_element_by_id("loading") {
            match result {
                Ok(()) => loading.remove(),
                Err(e) => loading.set_inner_html(&format!("Errore: {e:?}")),
            }
        }
    });
}
