fn main() {
    console_error_panic_hook::set_once();
    yew::Renderer::<self_improving_memory_web::app::App>::new().render();
}
