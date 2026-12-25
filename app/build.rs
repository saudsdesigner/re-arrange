fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/icon.ico");
        resource.set("ProductName", "RE Arrange");
        resource.set("FileDescription", "RE Arrange");
        if let Err(err) = resource.compile() {
            println!("cargo:warning=no icon in the program file: {err}");
        }
    }
}
