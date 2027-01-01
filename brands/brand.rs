// Shared by the build scripts of the crates: the brand that `BRAND` names, or the usual one.
use std::collections::HashMap;
use std::path::PathBuf;

const USUAL: &str = "Huedock";
const KEYS: [&str; 11] = ["name", "exe", "prefix", "company", "updates", "source", "skin", "home", "product", "tracking", "api"];
/// The layouts that crates/shell/src/views/home.rs knows.
const HOMES: [&str; 2] = ["board", "journal"];

pub struct Brand {
    #[allow(dead_code)]
    pub folder: PathBuf,
    values: HashMap<String, String>,
}
impl Brand {
    pub fn get(&self, key: &str) -> &str {
        &self.values[key]
    }
}

pub fn read() -> Brand {
    println!("cargo:rerun-if-env-changed=BRAND");
    let which = std::env::var("BRAND").ok().filter(|b| !b.is_empty()).unwrap_or(USUAL.into());
    let brands = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("cargo says where")).join("../../brands");
    let folder = brands.join(&which);
    println!("cargo:rerun-if-changed={}", folder.display());
    println!("cargo:rerun-if-changed={}", brands.join("brand.rs").display());
    let text = std::fs::read_to_string(folder.join("brand.toml")).unwrap_or_else(|e| panic!("brands/{which}/brand.toml: {e}"));
    let line = |l: &str| l.split_once('=').map(|(k, v)| (k.trim().to_string(), v.trim().trim_matches('"').to_string()));
    let values: HashMap<_, _> = text.lines().filter(|l| !l.trim_start().starts_with('#')).filter_map(line).collect();
    for k in KEYS {
        assert!(values.contains_key(k), "brands/{which}/brand.toml: no {k}");
    }
    let plain = |k: &str| !values[k].is_empty() && values[k].bytes().all(|b| b.is_ascii_alphanumeric());
    assert!(plain("exe") && plain("prefix"), "brands/{which}/brand.toml: exe and prefix are letters and digits");
    assert!(HOMES.contains(&values["home"].as_str()), "brands/{which}/brand.toml: home is one of {HOMES:?}");
    assert!(values["api"].is_empty() || values["api"].starts_with("https://") && values["api"].ends_with('/'), "brands/{which}/brand.toml: api is https and ends with a slash");
    let quiet = |k: &str| values[k].len() <= 40 && values[k].bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_-".contains(&b));
    assert!(quiet("product") && quiet("tracking"), "brands/{which}/brand.toml: product and tracking are small letters, digits, - and _");
    Brand { folder, values }
}
