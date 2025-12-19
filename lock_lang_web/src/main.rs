use wasm_bindgen::prelude::*;
use web_sys::{HtmlElement, js_sys::Function};

fn main() {
    todo!()
}

// TODO: hookup to the different divs for/input output
#[wasm_bindgen]
pub fn hookup_divs() {
    let window = web_sys::window().expect("should have global window");
    let document = window.document().expect("should have a document on window");
    let input_div = document.get_element_by_id("lock-lang-input");
    let output_div = document.get_element_by_id("lock-lang-output");

    if let Some(input_div) = input_div
        && let Some(output_div) = output_div
    {
        output_div.set_inner_html(&input_div.inner_html());

        let input_div_for_update = input_div.clone();

        let update_output_div: Function = Closure::<dyn Fn()>::new(move || {
            let input_div_content = input_div_for_update
                .text_content()
                .unwrap_or("NONE".to_string());
            output_div.set_inner_html(&input_div_content);
            println!("hello world!")
        })
        .into_js_value()
        .into();

        input_div
            .dyn_ref::<HtmlElement>()
            .expect("output div should be an `HtmlElement`")
            .set_onkeyup(Some(&update_output_div));
    }
}
