fn main() {
    // std-widgets (Button, LineEdit, ...) requires an explicit widget style.
    std::env::set_var("SLINT_STYLE", "fluent");
    slint_build::compile("ui/app.slint").expect("Failed to compile app.slint");
}
