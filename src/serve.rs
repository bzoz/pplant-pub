//! Widok 3D w programie na komputerze. Strone z `web/vr` pokazuje zwykla przegladarka, a podaje ja ten serwer:
//! tylko temu komputerowi, tylko do odczytu, tylko pliki z listy. Rusza przy pierwszym otwarciu widoku i konczy sie razem z gra.

use crate::order::ORDERS;
use crate::vr::DRAWN;
use std::borrow::Cow;
use std::io::{Read, Result, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Strona wbudowana przez build.rs, spakowana gzipem. Pusta, gdy program zbudowano bez niej.
static BUILT: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/widok.rs"));

/// Naglowek zadania nie moze byc dluzszy ani przychodzic dluzej. Przegladarka otwiera naraz kilka polaczen, a kazde ma swoj watek.
const HEAD: usize = 8192;
const WAIT: Duration = Duration::from_secs(5);
const MANY: usize = 32;

pub struct Page {
    pub name: String,
    pub body: Cow<'static, [u8]>,
    pub packed: bool,
}

/// Strona, ktora `tools/web.sh vr` zostawia w `target/web/vr`, dla programu uruchomionego ze zrodel.
fn beside() -> Option<PathBuf> {
    let dir = std::env::current_exe().ok()?.parent()?.parent()?.join("web").join("vr");
    dir.join("model_bg.wasm").is_file().then_some(dir)
}
/// Czy ten program ma co pokazac.
pub fn there() -> bool {
    !BUILT.is_empty() || beside().is_some()
}
pub fn pages() -> Vec<Page> {
    if !BUILT.is_empty() { return BUILT.iter().map(|(n, b)| Page { name: n.to_string(), body: Cow::Borrowed(b), packed: true }).collect() }
    let mut all = vec![];
    if let Some(dir) = beside() { gather(&dir, "", &mut all) }
    all
}
fn gather(dir: &Path, above: &str, all: &mut Vec<Page>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let (Ok(kind), Ok(name)) = (e.file_type(), e.file_name().into_string()) else { continue };
        let name = format!("{above}{name}");
        if kind.is_dir() { gather(&e.path(), &format!("{name}/"), all) } else if let Ok(b) = std::fs::read(e.path()) { all.push(Page { name, body: b.into(), packed: false }) }
    }
}

fn kind(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "wasm" => "application/wasm",
        "ttf" => "font/ttf",
        "webp" => "image/webp",
        "ogg" => "audio/ogg",
        _ => "text/plain; charset=utf-8",
    }
}
/// Zapisy, ktore widok 3D umie pokazac: projekty, kopie robocze, zaliczone zlecenia i to, co jest teraz na rysunku.
fn shown(file: &str) -> bool {
    file == DRAWN || file.ends_with(".json") || file.starts_with("kopia-") && file.ends_with(".txt") || ORDERS.iter().any(|o| o.done_file() == file)
}

struct Site {
    pages: Vec<Page>,
    folder: PathBuf,
    port: u16,
    busy: AtomicUsize,
}
struct Answer<'a> {
    code: &'static str,
    kind: &'static str,
    body: Cow<'a, [u8]>,
    packed: bool,
}

impl Site {
    fn no(code: &'static str) -> Answer<'static> {
        Answer { code, kind: "text/plain; charset=utf-8", body: Cow::Borrowed(code.as_bytes()), packed: false }
    }
    /// Odpowiedz na sam naglowek zadania. Sciezka musi byc na liscie litera w litere, wiec nie da sie z niej wyjsc.
    fn answer(&self, head: &str) -> Answer<'_> {
        let mut lines = head.split("\r\n");
        let mut first = lines.next().unwrap_or("").split(' ');
        let (Some(way), Some(to), Some("HTTP/1.1" | "HTTP/1.0"), None) = (first.next(), first.next(), first.next(), first.next()) else { return Self::no("400 Bad Request") };
        // Obca strona moze podstawic swoja nazwe pod ten adres, ale przegladarka wpisze ja wtedy w Host.
        let mut hosts = lines.filter_map(|l| l.split_once(':')).filter(|h| h.0.eq_ignore_ascii_case("host")).map(|h| h.1.trim());
        let ours = |h: &str| ["127.0.0.1", "localhost"].iter().any(|n| h.eq_ignore_ascii_case(&format!("{n}:{}", self.port)));
        if !hosts.next().is_some_and(ours) || hosts.next().is_some() { return Self::no("403 Forbidden") }
        if !matches!(way, "GET" | "HEAD") { return Self::no("405 Method Not Allowed") }
        let Some(name) = to.split('?').next().and_then(|p| p.strip_prefix("/vr/")) else { return Self::no("404 Not Found") };
        if name == "projekty.json" { return Answer { code: "200 OK", kind: "application/json", body: Cow::Owned(self.saves()), packed: false } }
        let name = if name.is_empty() { "index.html" } else { name };
        match self.pages.iter().find(|p| p.name == name) {
            Some(p) => Answer { code: "200 OK", kind: kind(name), body: Cow::Borrowed(&p.body), packed: p.packed },
            None => Self::no("404 Not Found"),
        }
    }
    /// Zapisy gracza jako lista `[plik, tresc]`.
    fn saves(&self) -> Vec<u8> {
        let mut files: Vec<String> = crate::store::all(&self.folder).into_iter().filter(|f| shown(f)).collect();
        files.sort();
        let all: Vec<(String, String)> = files.into_iter().filter_map(|f| { let t = crate::store::read(&self.folder.join(&f))?; Some((f, t)) }).collect();
        serde_json::to_vec(&all).unwrap_or_default()
    }
    fn talk(&self, mut c: TcpStream) -> Result<()> {
        c.set_read_timeout(Some(WAIT))?;
        c.set_write_timeout(Some(WAIT))?;
        let (start, mut head, mut part) = (Instant::now(), vec![], [0; 2048]);
        let end = loop {
            if let Some(n) = head.windows(4).position(|w| w == b"\r\n\r\n") { break n }
            if head.len() > HEAD || start.elapsed() > WAIT { return Ok(()) }
            let n = c.read(&mut part)?;
            if n == 0 { return Ok(()) }
            head.extend_from_slice(&part[..n]);
        };
        let head = String::from_utf8_lossy(&head[..end]);
        let a = self.answer(&head);
        let packed = if a.packed { "Content-Encoding: gzip\r\n" } else { "" };
        write!(c, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n{packed}Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nCross-Origin-Resource-Policy: same-origin\r\nConnection: close\r\n\r\n", a.code, a.kind, a.body.len())?;
        if !head.starts_with("HEAD ") { c.write_all(&a.body)? }
        c.flush()
    }
}

pub struct Server {
    port: u16,
}
impl Server {
    /// Zajmuje wolny port i podaje strone w tle, az do konca programu.
    pub fn open(pages: Vec<Page>, folder: PathBuf) -> Result<Server> {
        let door = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let port = door.local_addr()?.port();
        let site = Arc::new(Site { pages, folder, port, busy: AtomicUsize::new(0) });
        std::thread::Builder::new().name("widok 3D".into()).spawn(move || loop {
            let Ok((c, _)) = door.accept() else {
                std::thread::sleep(Duration::from_millis(50));
                continue;
            };
            if site.busy.fetch_add(1, Ordering::Relaxed) >= MANY {
                site.busy.fetch_sub(1, Ordering::Relaxed);
                continue;
            }
            let own = site.clone();
            let work = move || {
                let _ = own.talk(c);
                own.busy.fetch_sub(1, Ordering::Relaxed);
            };
            if std::thread::Builder::new().spawn(work).is_err() { site.busy.fetch_sub(1, Ordering::Relaxed); }
        })?;
        Ok(Server { port })
    }
    /// Pelny adres strony. Dopisek mowi jej, ze gra jest osobnym oknem, a nie karta obok.
    pub fn address(&self, to: &str) -> String {
        format!("http://127.0.0.1:{}/{to}&okno", self.port)
    }
}

/// Otwiera adres w domyslnej przegladarce. Falsz, gdy system jej nie uruchomil.
#[cfg(windows)]
pub fn browse(address: &str) -> bool {
    use windows::core::{w, HSTRING, PCWSTR};
    use windows::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    let done = unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(address), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
    // Tak ta funkcja mowi, ze sie udalo.
    done.0 as usize > 32
}
#[cfg(not(windows))]
pub fn browse(address: &str) -> bool {
    use std::process::{Command, Stdio};
    let tool = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    let Ok(mut c) = Command::new(tool).arg(address).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() else { return false };
    // Polecenie moze trwac tak dlugo jak przegladarka.
    std::thread::spawn(move || c.wait());
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(port: u16, text: &str) -> (String, Vec<u8>) {
        let mut c = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        c.write_all(text.as_bytes()).unwrap();
        let mut all = vec![];
        c.read_to_end(&mut all).unwrap();
        let n = all.windows(4).position(|w| w == b"\r\n\r\n").expect("naglowek");
        (String::from_utf8(all[..n].to_vec()).unwrap(), all[n + 4..].to_vec())
    }

    /// Serwer oddaje tylko pliki z listy i zapisy, ktore gra tez pokazuje, i tylko pod wlasnym adresem.
    #[test]
    fn podaje_tylko_swoje() {
        let folder = std::env::temp_dir().join(format!("elektrownia-widok-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        for (f, t) in [("Moja.json", "{\"ą\": 1}"), ("kopia-2.txt", "null\n{}"), (DRAWN, "rysunek"), ("zlecenie-1-zaliczone.txt", "z"), ("zlecenie-1.txt", "nie"), ("zlecenia.txt", "nie"), ("dyzur-program.txt", "nie")] { std::fs::write(folder.join(f), t).unwrap() }
        let page = |n: &str, b: &'static [u8], packed| Page { name: n.into(), body: Cow::Borrowed(b), packed };
        let s = Server::open(vec![page("index.html", b"<h1>", false), page("lib/a.js", b"\x1f\x8b", true), page("model_bg.wasm", b"\0asm", false), page("swiat/a.webp", b"RIFF", false)], folder.clone()).unwrap();
        assert_eq!(s.address("vr/?plik=a&pl"), format!("http://127.0.0.1:{}/vr/?plik=a&pl&okno", s.port));
        let get = |path: &str| ask(s.port, &format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n\r\n", s.port));
        for (path, kind, body) in [("/vr/", "text/html", &b"<h1>"[..]), ("/vr/?plik=x&pl", "text/html", b"<h1>"), ("/vr/index.html", "text/html", b"<h1>"), ("/vr/lib/a.js", "text/javascript", b"\x1f\x8b"), ("/vr/model_bg.wasm", "application/wasm", b"\0asm"), ("/vr/swiat/a.webp", "image/webp", b"RIFF")] {
            let (head, got) = get(path);
            assert!(head.starts_with("HTTP/1.1 200 OK\r\n") && head.contains(&format!("Content-Type: {kind}")) && head.contains(&format!("Content-Length: {}", body.len())), "{path}: {head}");
            assert_eq!(head.contains("Content-Encoding: gzip"), path.ends_with(".js"), "{path}");
            assert_eq!(got, body, "{path}");
        }
        let (_, list) = get("/vr/projekty.json");
        let list: Vec<(String, String)> = serde_json::from_slice(&list).unwrap();
        assert_eq!(list.iter().map(|f| f.0.as_str()).collect::<Vec<_>>(), ["Moja.json", "kopia-2.txt", DRAWN, "zlecenie-1-zaliczone.txt"]);
        assert_eq!(list[0].1, "{\"ą\": 1}");
        for path in ["/", "/vr", "/index.html", "/vr/nic.js", "/vr/../Cargo.toml", "/vr/..%2f..%2fCargo.toml", "/vr/lib/../index.html", "/vr/lib\\a.js", "/vr//index.html", "/vr/zlecenie-1.txt", "/vr/Moja.json", "/vr/C:/Windows/win.ini", "http://127.0.0.1/vr/"] {
            let (head, _) = get(path);
            assert!(head.starts_with("HTTP/1.1 404"), "{path}: {head}");
        }
        let port = s.port;
        for host in ["Host: example.com".to_string(), format!("Host: example.com:{port}"), "Host: 127.0.0.1".into(), format!("Host: 127.0.0.1:{}", port ^ 1), format!("Host: 127.0.0.1:{port}\r\nHost: example.com"), "X: y".into()] {
            assert!(ask(port, &format!("GET /vr/ HTTP/1.1\r\n{host}\r\n\r\n")).0.starts_with("HTTP/1.1 403"), "{host}");
        }
        assert!(ask(port, &format!("GET /vr/ HTTP/1.1\r\nhost: LOCALHOST:{port}\r\n\r\n")).0.starts_with("HTTP/1.1 200"));
        for way in ["POST", "PUT", "DELETE", "OPTIONS", "get"] {
            assert!(ask(port, &format!("{way} /vr/ HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n")).0.starts_with("HTTP/1.1 405"), "{way}");
        }
        let (head, body) = ask(port, &format!("HEAD /vr/ HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"));
        assert!(head.contains("Content-Length: 4") && body.is_empty());
        assert!(ask(port, "bzdura\r\n\r\n").0.starts_with("HTTP/1.1 400"));
        // Za dlugi naglowek zamyka polaczenie bez odpowiedzi, a kolejne zadania ida dalej.
        let mut c = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        let _ = c.write_all(&vec![b'a'; 3 * HEAD]);
        // Windows i Linux roznie zglaszaja zerwane polaczenie; wazne, ze nie przyszla zadna tresc.
        assert!(!matches!(c.read(&mut [0; 8]), Ok(n) if n > 0));
        assert!(get("/vr/").0.starts_with("HTTP/1.1 200"));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Wbudowana strona jest cala: bez polowy plikow widok 3D nie ruszy.
    #[test]
    fn wbudowana_strona_jest_cala() {
        if BUILT.is_empty() { return }
        for f in ["index.html", "main.js", "words.js", "model.js", "model_bg.wasm", "lib/three.module.min.js", "lib/three.core.min.js", "lib/LICENCJA-three.txt", "font/OFL.txt"] {
            assert!(BUILT.iter().any(|b| b.0 == f && b.1.starts_with(b"\x1f\x8b")), "{f}");
        }
    }
}
