//! Packs the languages. The `@` lines of each file stay as they are, because all of them are read to find the language of
//! Windows. The rest is squeezed, with the English texts apart: they are the same in every file.
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::{env, fs};

#[path = "../../brands/brand.rs"]
mod brand;

/// What the texts call the program. Its languages are kept in step with the project they come from.
const WRITTEN: &str = "Smooth";

/// A name for Windows: UTF-16 with a zero at the end.
fn wide(name: &str, text: String) -> String {
    let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
    format!("pub static {name}: [u16; {}] = {units:?};\n", units.len())
}
fn constants(b: &brand::Brand) -> String {
    let mut s = String::new();
    for (name, key) in [
        ("NAME", "name"),
        ("COMPANY", "company"),
        ("UPDATES", "updates"),
        ("SOURCE", "source"),
        ("SKIN", "skin"),
        ("HOME", "home"),
        ("PREFIX", "prefix"),
        ("ID", "exe"),
        ("PRODUCT", "product"),
        ("TRACKING", "tracking"),
        ("API", "api"),
    ] {
        s += &format!("pub const {name}: &str = {:?};\n", b.get(key));
    }
    s += &format!("pub const EXE: &str = {:?};\n", format!("{}.exe", b.get("exe")));
    s += &format!("pub const EXE_ARM: &str = {:?};\n", format!("{}-arm64.exe", b.get("exe")));
    let p = b.get("prefix");
    s += &format!("pub const TASKS: &str = {:?};\n", format!("{p}Tasks"));
    s += &wide("W_NAME", b.get("name").into());
    s += &wide("W_SETTINGS", format!("{}.toml", b.get("name")));
    for (name, end) in
        [("W_SHELL", "Shell"), ("W_HOST", "ShellHost"), ("W_HOOK", "ShellHook"), ("W_CALL", "ShellCall"), ("W_REAL_TASKS", ".Tasks"), ("W_CLEAR", ".Clear"), ("W_EVERYTHING", ".Everything")]
    {
        s += &wide(name, format!("{p}{end}"));
    }
    s
}

fn squeeze(lines: &[impl AsRef<str>]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec(lines.iter().map(AsRef::as_ref).collect::<Vec<_>>().join("\n").as_bytes(), 10)
}

fn texts(file: &str) -> impl Iterator<Item = (&str, &str)> {
    file.lines().filter(|l| !l.starts_with('@')).filter_map(|l| l.split_once(" = "))
}

fn main() {
    println!("cargo:rerun-if-changed=src/lang");
    let brand = brand::read();
    let out = env::var("OUT_DIR").expect("cargo says where to");
    let write = |name: String, what: &[u8]| fs::write(Path::new(&out).join(name), what).expect("the packed languages can be written");
    write("brand.rs".into(), constants(&brand).as_bytes());
    let mut files: Vec<_> = fs::read_dir("src/lang").expect("src/lang").flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|x| x == "txt")).collect();
    files.sort();
    let files: Vec<_> = files.iter().map(|p| (p.file_stem().unwrap_or_default().to_string_lossy(), fs::read_to_string(p).expect("a language is UTF-8"))).collect();

    let mut keys = vec![];
    let mut seen = HashSet::new();
    for (_, all) in &files {
        keys.extend(texts(all).map(|(key, _)| key).filter(|k| seen.insert(*k)));
    }
    write("keys".into(), &squeeze(&keys));
    for (code, all) in &files {
        let head: Vec<_> = all.lines().take_while(|l| l.starts_with('@')).collect();
        write(format!("{code}.head"), head.join("\n").as_bytes());
        let own: HashMap<_, _> = texts(all).collect();
        // A text that is missing leaves its line empty. English has none at all.
        let lines: Vec<_> = keys.iter().map(|k| own.get(k).map_or(String::new(), |v| v.trim().replace(WRITTEN, brand.get("name")))).collect();
        write(format!("{code}.texts"), &if own.is_empty() { vec![] } else { squeeze(&lines) });
    }
}
