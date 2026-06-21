use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::PlycadApp;

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();

    wasm_bindgen_futures::spawn_local(async {
        let canvas = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id("plycad_canvas"))
            .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .expect("failed to find canvas element");

        let result = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(Box::new(PlycadApp::new(cc)))),
            )
            .await;

        if let Err(error) = result {
            panic!("failed to start PlyCAD: {error:?}");
        }
    });
}
