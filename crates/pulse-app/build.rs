fn main() {
    // pulse.exe's icon (Explorer, the taskbar, shortcuts): Pulse's launcher icon
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("icons/pulse.ico");
        // the name Windows shows in the volume mixer, Task Manager and "Open with"
        res.set("FileDescription", "Pulse");
        res.set("ProductName", "Pulse");
        // INFALLIBLE: a Windows build without its icon should stop with the reason.
        res.compile().unwrap_or_else(|e| panic!("icon: {e}"));
    }
    let config = slint_build::CompilerConfiguration::new().with_style("material-dark".into());
    // INFALLIBLE: a broken .slint file should stop the build with the compiler's message.
    slint_build::compile_with_config("ui/app.slint", config).unwrap_or_else(|e| panic!("{e}"));
}
