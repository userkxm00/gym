fn main() {
    // std-widgets (Button, LineEdit, ...) requires an explicit widget style.
    let config = slint_build::CompilerConfiguration::new().with_style("fluent".to_string());
    slint_build::compile_with_config("ui/app.slint", config).expect("Failed to compile app.slint");
}
