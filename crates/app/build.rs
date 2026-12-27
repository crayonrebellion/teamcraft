//! Puts the icon and the version into the program for Windows.
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    let mut data = winresource::WindowsResource::new();
    data.set_icon("assets/icon.ico").set("ProductName", "Glimmerdeep").set("FileDescription", "Glimmerdeep");
    // The game also works without an icon, for example when the resource compiler is not there.
    if let Err(problem) = data.compile() { println!("cargo:warning=The program has no icon: {problem}"); }
}
