//! Wybiera zestaw dzwiekow: prywatny, jezeli jest w katalogu, a inaczej ten do rozdawania.
fn main() {
    let root = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let own = format!("{root}/assets/elevenlabs");
    let free = std::env::var_os("ELEKTROWNIA_WOLNE_DZWIEKI").is_some();
    let dir = if !free && std::path::Path::new(&own).is_dir() { own.clone() } else { format!("{root}/assets/dzwieki") };
    println!("cargo:rustc-env=DZWIEKI={dir}");
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rerun-if-env-changed=ELEKTROWNIA_WOLNE_DZWIEKI");
}
