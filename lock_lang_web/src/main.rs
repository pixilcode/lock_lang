use leptos::prelude::*;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(Repl);
}

#[component]
fn Repl() -> impl IntoView {
    let (content, set_content) = signal("".to_string());

    view! {
        <div
            class="lock-lang-input"
            contenteditable="plaintext-only"
            on:keyup:target=move |ev| set_content.set(ev.target().text_content().unwrap_or_default())
        >
        Hello!
        </div>
        <div class="lock-lang-output">{move || content.get()}</div>
    }
}
