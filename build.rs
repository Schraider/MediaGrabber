fn main() {
    println!("cargo:rerun-if-changed=icon.ico");
    println!("cargo:rerun-if-changed=web");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("icon.ico").set("ProductName", "Media Grabber").set("FileDescription", "Media Grabber");
    res.compile().expect("icon and version information");
}
