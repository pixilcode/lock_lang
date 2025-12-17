use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn hello_world() -> String {
    "hello world!".to_string()
}

// TODO: hookup to the different divs for/input output
#[wasm_bindgen]
pub fn hookup_divs() {}
