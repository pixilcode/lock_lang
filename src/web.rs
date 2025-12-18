use wasm_bindgen::prelude::*;

// TODO: hookup to the different divs for/input output
#[wasm_bindgen]
pub fn hookup_divs() {
    let window = web_sys::window().expect("should have global window");
    let document = window.document().expect("should have a document on window");
    let input_div = document.get_element_by_id("lock-lang-input");
    let output_div = document.get_element_by_id("lock-lang-output");

    let input = input_div
        .map(|div| div.inner_html())
        .unwrap_or("INPUT NOT FOUND".to_string());

    output_div
        .map(|div| div.set_inner_html(&input))
        .unwrap_or(())
}
