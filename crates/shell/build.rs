//! Gives the program its icon, its manifest and what Explorer says about it.
#[path = "../../brands/brand.rs"]
mod brand;

fn main() {
    let brand = brand::read();
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon(&brand.folder.join("Assets/app.ico").to_string_lossy())
        .set_manifest_file("res/app.manifest")
        .set("ProductName", brand.get("name"))
        .set("FileDescription", brand.get("name"))
        .set("CompanyName", brand.get("company"))
        .set("OriginalFilename", &format!("{}.exe", brand.get("exe")))
        .set("InternalName", brand.get("exe"))
        .set("LegalCopyright", &format!("{} and the Smooth contributors, GPL-3.0", brand.get("company")));
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
