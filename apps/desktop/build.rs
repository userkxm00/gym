fn main() {
    // std-widgets (Button, LineEdit, ...) requires an explicit widget style.
    let config = slint_build::CompilerConfiguration::new().with_style("fluent".to_string());
    slint_build::compile_with_config("ui/app.slint", config).expect("Failed to compile app.slint");
    set_windows_icon();
}

/// Embed the GymFlow logo as the Windows executable icon.
#[cfg(target_family = "windows")]
fn set_windows_icon() {
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../../packaging/app.ico");
    res.set("ProductName", "GymFlow");
    res.set("FileDescription", "GymFlow - Gestion de salle de sport");
    res.set("CompanyName", "GymFlow");
    if let Err(e) = res.compile() {
        eprintln!("warning: winresource failed: {e}");
    }
}

#[cfg(not(target_family = "windows"))]
fn set_windows_icon() {}
