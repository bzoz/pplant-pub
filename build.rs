//! Wybiera zestaw dzwiekow i wbudowuje strone widoku 3D.
use std::path::Path;

/// Prywatny zestaw dzwiekow, jezeli jest w katalogu, a inaczej ten do rozdawania.
fn main() {
    let root = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let own = format!("{root}/assets/elevenlabs");
    let free = std::env::var_os("ELEKTROWNIA_WOLNE_DZWIEKI").is_some();
    let dir = if !free && std::path::Path::new(&own).is_dir() { own.clone() } else { format!("{root}/assets/dzwieki") };
    println!("cargo:rustc-env=DZWIEKI={dir}");
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rerun-if-env-changed=ELEKTROWNIA_WOLNE_DZWIEKI");
    view();
}

/// Strona widoku 3D dla programu na komputerze: katalog zbudowany przez `tools/web.sh vr` podaje ELEKTROWNIA_WIDOK.
/// Bez tej zmiennej lista jest pusta i gra buduje sie jak zwykle.
fn view() {
    println!("cargo:rerun-if-env-changed=ELEKTROWNIA_WIDOK");
    let out = std::env::var("OUT_DIR").unwrap();
    let mut list = String::from("&[\n");
    let web = std::env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|a| a == "wasm32");
    if let Some(dir) = std::env::var("ELEKTROWNIA_WIDOK").ok().filter(|d| !web && !d.is_empty()) {
        println!("cargo:rerun-if-changed={dir}");
        assert!(Path::new(&dir).join("model_bg.wasm").is_file(), "ELEKTROWNIA_WIDOK={dir}: nie ma tam strony. Zbuduj ja: bash tools/web.sh vr");
        pack(Path::new(&dir), "", Path::new(&out), &mut list, &mut 0);
    }
    std::fs::write(Path::new(&out).join("widok.rs"), list + "]").unwrap();
}
fn pack(dir: &Path, above: &str, out: &Path, list: &mut String, n: &mut usize) {
    let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap()).collect();
    files.sort_by_key(|e| e.file_name());
    for e in files {
        let name = format!("{above}{}", e.file_name().into_string().unwrap());
        if e.path().is_dir() {
            pack(&e.path(), &format!("{name}/"), out, list, n);
            continue;
        }
        let to = out.join(format!("widok-{n}.gz"));
        let mut z = flate2::write::GzEncoder::new(std::fs::File::create(&to).unwrap(), flate2::Compression::best());
        std::io::copy(&mut std::fs::File::open(e.path()).unwrap(), &mut z).unwrap();
        z.finish().unwrap();
        *list += &format!("    ({name:?}, include_bytes!({:?})),\n", to.to_str().unwrap());
        *n += 1;
    }
}
