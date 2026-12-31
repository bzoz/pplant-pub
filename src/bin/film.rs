//! Nagrywa film albo zrzut bez okna.
//! film plik.mp4|plik.png sekundy [--plan szkolny|testowy|bwr|rbmk|plik.json] [--size 2560x1440] [polecenia...]
//! "czas:shot plik.png" zapisuje po drodze te klatke, a "czas:where" wypisuje, gdzie na obrazie leza elementy.
//! "--procesor" zapisuje ostatni obraz takze tak, jak rysuje go gra bez karty graficznej (src/soft.rs), do pliku z dopiskiem -procesor.
//! Polecenie to "czas:nazwa argumenty", np. "3:start" "5:break feed" "8:scram" "2:real" "1:click 200 300" (punkt rysunku).

use elektrownia::app::{App, Input, Key, Stroke, Tool};
use elektrownia::audio::{Mixer, SR};
use elektrownia::paint::Press;
use elektrownia::plan::{Fuel, Kind, Plan, Role};
use elektrownia::plant::{Break, Trip};
use std::io::Write;
use std::process::{Command, Stdio};

fn design(name: &str) -> Plan {
    match name {
        "szkolny" => Plan::ready(Fuel::Pool),
        "testowy" => Plan::ready(Fuel::Test),
        "bwr" => Plan::ready(Fuel::Bwr),
        "rbmk" => Plan::ready(Fuel::Rbmk),
        "pwr" => Plan::ready(Fuel::Pwr),
        "okret" => Plan::preset(Fuel::Sub),
        "candu" => Plan::preset(Fuel::Heavy),
        "kule" => Plan::preset(Fuel::Pebble),
        "silnik" => Plan::preset(Fuel::Rocket),
        "upust" => Plan::warmed(Fuel::Bwr),
        "upust-pwr" => Plan::warmed(Fuel::Pwr),
        "upust-rbmk" => Plan::warmed(Fuel::Rbmk),
        "modul" => Plan::staged(Fuel::Bwr),
        "modul-pwr" => Plan::staged(Fuel::Pwr),
        "duza" => { let mut p = Plan::staged(Fuel::Bwr); p.warm(Kind::Heater.size()); p }
        "duza-pwr" => { let mut p = Plan::staged(Fuel::Pwr); p.warm(Kind::Heater.size()); p }
        "stolica" => elektrownia::order::large(),
        "czajnik" => Plan::kettle(),
        "magiczny" => Plan::preset(Fuel::Magic),
        f => Plan::load(&std::fs::read_to_string(f).unwrap()).unwrap(),
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let value = |n: &str| a.iter().position(|x| x == n).map(|i| a[i + 1].clone());
    let (out, secs) = (a[0].clone(), a[1].parse::<f32>().expect("sekundy"));
    let size = value("--size").unwrap_or("2560x1440".into());
    let (w, h) = size.split_once('x').map(|(w, h)| (w.parse::<u32>().unwrap(), h.parse::<u32>().unwrap())).unwrap();
    let still = out.ends_with(".png");
    let fps = 60;

    let mut app = App::new();
    app.folder = std::env::temp_dir().join("elektrownia-film");
    if let Some(p) = value("--plan") {
        app.open(design(&p));
    }
    let mut script: Vec<(f32, Vec<String>)> = a[2..]
        .iter()
        .filter_map(|c| {
            let (t, c) = c.split_once(':')?;
            Some((t.parse().ok()?, c.split(' ').map(str::to_string).collect()))
        })
        .collect();
    script.sort_by(|a, b| a.0.total_cmp(&b.0));

    // Poza Windows DirectX nie ma. Na Linuksie bez karty wystarcza Vulkan liczony na procesorze (mesa-vulkan-drivers).
    let backends = if cfg!(windows) { wgpu::Backends::DX12 } else { wgpu::Backends::PRIMARY };
    let inst = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends, ..Default::default() });
    let ad = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() })).expect("karta");
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut press = pollster::block_on(Press::new(&ad, format));
    let tex = press.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let row = (w * 4).div_ceil(256) * 256;
    let buf = press.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (row * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });

    let raw = ["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba"];
    let tmp = format!("{out}.obraz.mp4");
    let mut enc = (!still).then(|| {
        Command::new("ffmpeg")
            .args(raw)
            .args(["-s", &size, "-r", &fps.to_string(), "-i", "-"])
            .args(["-c:v", "h264_nvenc", "-preset", "p5", "-cq", "21", "-pix_fmt", "yuv420p", &tmp])
            .stdin(Stdio::piped())
            .spawn()
            .expect("ffmpeg")
    });
    let mut mix = Mixer::new();
    let mut sound: Vec<u8> = vec![];
    let mut input = Input { mouse: [w as f32 / 2.0, h as f32 - 3.0], ..Default::default() };
    let (mut most, mut slow, mut n, mut wet) = (0, 0.0f32, 0, 0.0f32);
    let mut spent: Vec<f32> = vec![];
    let frames = (secs * fps as f32).max(1.0) as u32;
    let start = std::time::Instant::now();
    let save = |data: &[u8], to: &str| {
        let mut p = Command::new("ffmpeg").args(raw).args(["-s", &size, "-i", "-", "-frames:v", "1", to]).stdin(Stdio::piped()).spawn().unwrap();
        p.stdin.take().unwrap().write_all(data).unwrap();
        assert!(p.wait().unwrap().success());
    };
    for f in 0..frames {
        let mut shots: Vec<String> = vec![];
        let t = f as f32 / fps as f32;
        input.pressed = false;
        input.tap = false;
        input.released = false;
        input.keys.clear();
        input.strokes.clear();
        input.wheel = 0.0;
        while script.first().is_some_and(|c| c.0 <= t) {
            let c = script.remove(0).1;
            let num = |n: usize| c[n].parse::<f32>().unwrap();
            let kind = |s: &str| serde_json::from_str::<Kind>(&format!("\"{s}\"")).expect("element");
            match c[0].as_str() {
                // Gra od nowa z tym projektem albo z menu: kilka scen w jednym uruchomieniu.
                "fresh" => {
                    let dpi = app.dpi;
                    app = App::new();
                    (app.folder, app.dpi) = (std::env::temp_dir().join("elektrownia-film"), dpi);
                    if let Some(p) = c.get(1) { app.open(design(p)) }
                }
                "start" => app.start(),
                // Silnik statku: "rocket" i kolejne rozkazy: zawor, pompa, stop, wirnik, beben, naraz, rura, zacinka, gwaltem, wodor=tony, a liczba przeskakuje tyle sekund.
                "rocket" => for w in &c[1..] {
                    let p = &mut app.run.as_mut().unwrap().plant;
                    match w.as_str() {
                        "zawor" => p.open_tank(!p.rocket.open),
                        "pompa" => p.spin_up(!p.rocket.spin),
                        "stop" => p.trip(elektrownia::plant::Trip::Manual),
                        "wirnik" => p.fail_pump(),
                        "beben" => p.fail_drum(),
                        "naraz" => p.fail_drums(),
                        "rura" => p.fail_pipe(),
                        "zacinka" => p.fail_valve(),
                        "gwaltem" => p.rocket.hasty = true,
                        "reczny" => (p.auto, p.guard) = (false, false),
                        t if t.starts_with("wodor=") => p.rocket.tank = 1000.0 * t[6..].parse::<f64>().unwrap(),
                        t => p.run(t.parse().unwrap()),
                    }
                },
                "cold" => app.start_cold(),
                "duty" => app.duty(num(1) as u64),
                "dpi" => app.dpi = num(1),
                // Jak na stronie internetowej: z przyciskiem widoku 3D. Drugie to program na komputerze, ktory tez go ma.
                "web" => (app.field, app.solid) = (true, true),
                "solid" => app.solid = true,
                "tab" => app.chapter = Some(num(1) as usize),
                "order" => app.take(num(1) as usize),
                // Strona zlecenia w menu i zaliczona elektrownia z pliku: numer, plik i plik z ta, z ktorej urosla.
                "offer" => (app.menu, app.offer) = (true, Some(num(1) as usize)),
                "built" => {
                    let n = num(1) as usize;
                    let all: Vec<String> = c[2..].iter().map(|f| std::fs::read_to_string(f).unwrap().lines().collect()).collect();
                    std::fs::create_dir_all(&app.folder).unwrap();
                    std::fs::write(app.folder.join(format!("zlecenie-{}-zaliczone.txt", elektrownia::order::ORDERS[n].slot + 1)), all.join("\n")).unwrap();
                    let mut b = app.deals();
                    b.0[n] = 78;
                    std::fs::write(app.folder.join("zlecenia.txt"), b.save()).unwrap();
                }
                // Proba przechodzona recznie: "solo jam" liczy proby i siada do tej jednej; "pass 600" posuwa ja o tyle sekund modelu.
                "solo" => {
                    app.try_out();
                    while app.trials.as_ref().unwrap().iter().any(|t| t.done.is_none()) { app.attempt() }
                    let n = app.trials.as_ref().unwrap().iter().position(|t| format!("{:?}", t.case).to_lowercase() == c[1]).expect("proba");
                    app.go_solo(n);
                }
                "pass" => for _ in 0..(num(1) / 10.0) as usize { let r = app.run.as_mut().unwrap(); r.speed = 10.0; r.step(1.0, &app.plan) }
                "tryout" => { app.try_out(); while app.trials.as_ref().is_some_and(|t| t.iter().any(|t| t.done.is_none())) { app.attempt() } }
                "ownduty" => app.order_duty(num(1) as u64),
                // Dyzur w stolicy z usterka nowej czesci od 19:00: "capital rurka" albo "capital osuszacz".
                "capital" => {
                    app.take(elektrownia::order::CAPITAL);
                    app.plan = elektrownia::order::large();
                    app.check = app.plan.check();
                    app.order_duty(1);
                    let d = app.run.as_mut().unwrap().shift.as_mut().unwrap();
                    (d.crisis, d.stall, d.also, d.from) = (None, None, None, 3600.0);
                    d.fault = if c[1] == "rurka" { elektrownia::shift::Place::Coil } else { elektrownia::shift::Place::Dryer };
                }
                "goto" => {
                    let r = app.run.as_mut().unwrap();
                    // Dwa bloki: oba tak samo ida za zapotrzebowaniem, chyba ze chory ma zejsc na naprawe.
                    if let Some(o) = app.twin.as_mut().and_then(|t| t.run.as_mut()) {
                        r.speed = 60.0;
                        while r.plant.time < num(1) as f64 * 3600.0 {
                            let d = r.shift.as_ref().unwrap();
                            if d.done { break }
                            let (e, q) = ((d.demand(r.plant.time) - d.given(&r.plant)) / d.full, d.pair.as_ref().unwrap());
                            let ill = (d.mending().is_some() && c.len() > 2).then_some(q.sick);
                            let here = q.here;
                            for (n, p) in [(here, &mut r.plant), (1 - here, &mut o.plant)] { p.target = if ill == Some(n) { 0.05 } else { (p.target + 0.5 * e).clamp(0.05, 1.0) } }
                            r.pair(o, 1.0, &app.plan);
                        }
                        continue;
                    }
                    let mut d = r.shift.take().unwrap();
                    while !d.done && r.plant.time < num(1) as f64 * 3600.0 {
                        r.plant.target = (r.plant.target + 2.0e-4 * (d.demand(r.plant.time) - r.plant.electric) / d.full).clamp(0.05, 1.0);
                        r.plant.step();
                        d.step(&mut r.plant, 0.01);
                    }
                    r.shift = Some(d);
                }
                // Sama godzina dyzuru, bez liczenia tego, co po drodze.
                "clock" => app.run.as_mut().unwrap().plant.time = num(1) as f64 * 3600.0,
                "block" => app.swap_block(),
                // Ekipa jedzie prosto do usterki.
                "crew" => {
                    let r = app.run.as_mut().unwrap();
                    let d = r.shift.as_mut().unwrap();
                    let was = d.pair.as_ref().map(|q| q.here);
                    if let Some(q) = &mut d.pair { q.here = q.sick }
                    d.send(c.get(1).map_or(d.fault, |n| d.places()[n.parse::<usize>().unwrap()]), r.plant.time);
                    if let Some(q) = &mut d.pair { q.here = was.unwrap() }
                }
                // Zawory i wozy, a w PWR obejscie turbiny.
                "rescue" => {
                    let p = &mut app.run.as_mut().unwrap().plant;
                    if p.spec.primary.is_some() { (p.bypass_auto, p.bypass_set) = (false, 1.0) } else { (p.blow, p.trucks) = (true, true) }
                }
                // Nagla awaria za sekunde: "strike siec|rura|woda", a "crew 0-3" wysyla ekipe do pola tablicy.
                "strike" => {
                    use elektrownia::shift::Mishap::*;
                    let r = app.run.as_mut().unwrap();
                    let kind = match c[1].as_str() { "siec" => Grid, "rura" => Rupture, _ => Water };
                    let d = r.shift.take().unwrap();
                    r.shift = Some(d.struck(kind, r.plant.time + 1.0).twice([0.5; 2], r.plant.spec.primary.is_some()));
                }
                // Ukryta usterka zaczyna sie teraz: "fault hel".
                "fault" => {
                    let r = app.run.as_mut().unwrap();
                    let d = r.shift.as_mut().unwrap();
                    (d.fault, d.from, d.stall) = (elektrownia::shift::Place::Helium, r.plant.time, None);
                }
                // Za sekunde staje jedna pompa: "halt woda|chlodzenie|obieg".
                "halt" => {
                    use elektrownia::plant::Circle::*;
                    let r = app.run.as_mut().unwrap();
                    let of = match c[1].as_str() { "woda" => Feed, "chlodzenie" => Cool, _ => Recirc };
                    let d = r.shift.take().unwrap();
                    r.shift = Some(d.stalled(of, 0.0, r.plant.time + 1.0));
                }
                "roll" => app.run.as_mut().unwrap().plant.roll(),
                "sync" => app.run.as_mut().unwrap().plant.sync(),
                "reset" => assert!(app.run.as_mut().unwrap().plant.reset()),
                "topic" => app.topic = num(1) as usize,
                "map" => { app.layer = num(1) as usize; app.map = app.layer < 5 }
                "trials" => {
                    app.try_out();
                    while app.trials.as_ref().unwrap().iter().any(|t| t.done.is_none()) { app.attempt() }
                }
                "equip" => {
                    let k = kind(&c[1]);
                    app.plan.equip(k, num(2));
                    app.check = app.plan.check();
                    app.fit = true;
                }
                // Wyposazenie obudowy: "kit sprd" to natrysk, plytki, zbiornik na dachu i misa; bez liter zostaje sama obudowa.
                "kit" => {
                    let (i, w) = (app.plan.first(Kind::Containment).unwrap().id, c.get(1).map_or("", |w| w));
                    app.plan.item_mut(i).unwrap().extra = elektrownia::plant::Kit { spray: w.contains('s'), plates: w.contains('p'), dish: w.contains('d'), roof: w.contains('r') };
                    app.check = app.plan.check();
                }
                "raise" => {
                    let i = app.plan.first(kind(&c[1])).unwrap().id;
                    app.plan.item_mut(i).unwrap().at[1] -= num(2);
                    app.check = app.plan.check();
                }
                "pick" => app.chosen = Some(app.plan.first(kind(&c[1])).unwrap().id),
                "tube" => app.run.as_mut().unwrap().plant.tube = true,
                // Woda w turbinie: "wet rurka" albo "wet osuszacz"; druga liczba to zuzycie lopatek albo poziom na poczatek.
                "wet" => {
                    let w = &mut app.run.as_mut().unwrap().plant.wet;
                    if c[1] == "rurka" { (w.tube, w.shell) = (1.0, c.get(2).map_or(0.0, |v| v.parse().unwrap())) } else { (w.clog, w.worn) = (0.75, c.get(2).map_or(0.0, |v| v.parse().unwrap())) }
                }
                "bleed" => app.run.as_mut().unwrap().plant.bleed = false,
                // Silnik drugiego wtrysku ma juz tyle stopni.
                "motor" => app.run.as_mut().unwrap().plant.backup.motor = num(1) as f64,
                "hits" => app.run.as_mut().unwrap().plant.wet.hits = num(1) as f64,
                "blackout" => app.run.as_mut().unwrap().plant.blackout(),
                // Burza na trwajacym dyzurze, a po "start" takze w kazdej innej elektrowni: za ile minut gra o niej powie, 0 zaciete zawory szybkie albo 1 obejscie. Potem "house": praca na wlasne potrzeby.
                "storm" => {
                    let r = app.run.as_mut().unwrap();
                    let d = r.shift.take().unwrap_or_else(|| elektrownia::shift::Shift::new(3, r.plant.electric)).blown([0.0, 0.0, num(2) as f64, 0.5], true);
                    r.shift = Some(d);
                    let q = r.shift.as_mut().unwrap().storm.as_mut().unwrap();
                    (q.told, q.at) = (r.plant.time + 60.0 * num(1) as f64, r.plant.time + 60.0 * num(1) as f64 + 1560.0);
                }
                // Ekipa sprawdzila juz oba zawory.
                "tested" => app.run.as_mut().unwrap().shift.as_mut().unwrap().storm.as_mut().unwrap().seen = [true; 2],
                "hot" => app.run.as_mut().unwrap().shift.as_mut().unwrap().heat = Some(elektrownia::heat::Heat::new(num(1) as f64)),
                "flow" => { let r = app.run.as_mut().unwrap(); r.plant.by_flow = num(1) > 0.0; if let Some(d) = &mut r.shift { d.loose = true } }
                "house" => app.run.as_mut().unwrap().plant.house = true,
                "street" => app.run.as_mut().unwrap().plant.sync(),
                "wave" => app.run.as_mut().unwrap().plant.drown(),
                "month" => { app.run.as_mut().unwrap().month(); }
                "open" => {
                    let r = app.run.as_mut().unwrap();
                    if r.plant.scram.is_none() { r.plant.trip(Trip::Manual); r.plant.run(60.0) }
                    assert!(r.open_up());
                }
                "hall" => {
                    app.enter(true);
                    if c.len() > 1 { app.bay = num(1) as usize }
                }
                // Cala robota dzwigu od razu: "crane rack 5" chwyta albo puszcza w tym miejscu.
                "crane" => {
                    use elektrownia::hall::Spot;
                    let n = c.get(2).map_or(0, |n| n.parse().unwrap());
                    let to = match c[1].as_str() { "stack" => Spot::Stack, "rest" => Spot::Rest(n), "core" => Spot::Core(n), "rack" => Spot::Rack(n), "truck" => Spot::Truck(n), "cell" => Spot::Cell(n), "pit" => Spot::Pit, "pad" => Spot::Pad(n), x => panic!("{x}") };
                    let r = app.run.as_mut().unwrap();
                    let h = r.hall.as_mut().unwrap();
                    let was = h.load.is_some();
                    h.aim(Some(to), [0.0; 2]);
                    h.then = true;
                    // Z czwartym slowem hak dopiero rusza.
                    if c.len() < 4 {
                        for _ in 0..4000 { if h.load.is_some() != was { break } h.step(1.0 / 60.0, &mut r.plant) }
                        assert!(h.load.is_some() != was, "{c:?}: {:?}", h.news);
                    }
                }
                "arrows" => input.keys.push(if num(1) < 0.0 { Key::Left } else { Key::Right }.into()),
                "shut" => app.run.as_mut().unwrap().close_up(),
                "swap" => assert!(app.run.as_mut().unwrap().plant.change(num(1) as usize)),
                "clad" | "blunt" => {
                    let i = app.plan.first(Kind::Core).unwrap().id;
                    let q = app.plan.item_mut(i).unwrap();
                    if c[0] == "blunt" { q.blunt = true } else { q.clad = elektrownia::clad::Clad::ALL[num(1) as usize] }
                    app.check = app.plan.check();
                    app.chosen = Some(i);
                }
                "enrich" => {
                    let i = app.plan.first(Kind::Core).unwrap().id;
                    app.plan.item_mut(i).unwrap().enrich = num(1);
                    app.check = app.plan.check();
                    app.chosen = Some(i);
                }
                "real" => app.real = true,
                "look" => app.look(num(1)),
                "whole" => (app.whole, app.fit) = (true, true),
                "blocks" => app.real = false,
                "lesson" => app.learn(num(1) as usize),
                // Gotowy rysunek lekcji i od razu ten krok.
                "step" => {
                    app.plan = app.lesson.as_ref().unwrap().model.clone();
                    app.check = app.plan.check();
                    // Lekcja moze miec w tym kroku inna elektrownie.
                    app.lesson.as_mut().unwrap().at = num(1) as usize;
                    app.start();
                    let l = app.lesson.as_mut().unwrap();
                    (l.at, l.launched) = (num(1) as usize, 1);
                }
                // Krok lekcji w projekcie, bez uruchamiania.
                "edit" => {
                    if num(1) > 0.0 { app.plan = app.lesson.as_ref().unwrap().model.clone() }
                    app.check = app.plan.check();
                    app.lesson.as_mut().unwrap().at = num(1) as usize;
                }
                "size" => {
                    let i = app.plan.first(kind(&c[1])).unwrap().id;
                    let i = app.plan.item_mut(i).unwrap();
                    let n = num(2) as usize;
                    (i.at[n], i.size[n]) = (i.at[n] - (num(3) - i.size[n]) / 2.0, num(3));
                    app.check = app.plan.check();
                    app.fit = true;
                }
                // Suwak warsztatu; magia nadaza za nim bez rysowania.
                "dial" => {
                    let r = app.run.as_mut().unwrap();
                    let b = r.bench.as_mut().unwrap();
                    b.was = Some(b.parts());
                    b.set[num(1) as usize] = num(2) as f64;
                    for _ in 0..12000 { b.step(&mut r.plant) }
                }
                "refit" => app.refit(if c[1] == "rbmk" { Fuel::Rbmk } else { Fuel::Bwr }),
                "earlier" => app.lesson.as_mut().unwrap().back = num(1) as usize,
                "rules" => { app.automation(true); app.rule = c.get(1).map(|n| n.parse().unwrap()) }
                // Gotowy program (0-2) za stery i strona z nim; "program -1" otwiera sama strone.
                "program" => {
                    if num(1) >= 0.0 {
                        let text = elektrownia::pilot::READY[num(1) as usize].text[elektrownia::tr::english() as usize].into();
                        app.set_program(Some(elektrownia::pilot::Program { on: true, text, own: None }));
                    }
                    app.coding();
                }
                // Zamyka strone automatyki albo programu.
                "leave" => app.automation(false),
                // Doba na probe; z liczba tylko do tej czesci.
                "contest" => {
                    app.contest();
                    while app.contest.as_ref().unwrap().part() < c.get(1).map_or(1.0, |v| v.parse().unwrap()) { app.race() }
                }
                // Program z pliku.
                "code" => { app.set_program(Some(elektrownia::pilot::Program { on: true, text: std::fs::read_to_string(&c[1]).unwrap(), own: None })); app.coding() }
                // Pisanie w edytorze, gdy ma fokus: "type tekst" albo "stroke down shift"; \n to Enter.
                "type" => for (n, t) in c[1..].join(" ").split("\\n").enumerate() {
                    if n > 0 { input.strokes.push(Stroke { key: Some(Key::Enter), ..Default::default() }) }
                    input.strokes.push(Stroke { text: t.into(), ..Default::default() });
                }
                "stroke" => {
                    let k = match c[1].as_str() { "up" => Key::Up, "down" => Key::Down, "left" => Key::Left, "right" => Key::Right, "home" => Key::Home, "end" => Key::End, "tab" => Key::Tab, "a" => Key::A, "z" => Key::Z, x => panic!("{x}") };
                    input.strokes.push(Stroke { key: Some(k), ctrl: c.contains(&"ctrl".into()), shift: c.contains(&"shift".into()), ..Default::default() });
                }
                "phone" => app.dpi = num(1),
                "alone" => if let Some(r) = &mut app.run { r.leave_alone() },
                "tap" => app.run.as_mut().unwrap().plant.tap = true,
                "keeper" => {
                    let k = &mut app.run.as_mut().unwrap().plant.keeper;
                    k.auto = false;
                    match c[1].as_str() { "heat" => k.heat = true, "spray" => k.spray = true, "fill" => k.fill = true, _ => k.drain = true }
                }
                "jam" => app.run.as_mut().unwrap().plant.jam(),
                "dump" => app.run.as_mut().unwrap().plant.dump(),
                "bypass" => {
                    let p = &mut app.run.as_mut().unwrap().plant;
                    (p.bypass_auto, p.bypass_set) = (false, num(1) as f64);
                }
                "dry" => {
                    let p = &mut app.run.as_mut().unwrap().plant;
                    (p.injection_ok, p.feed_on, p.recirc_on) = (false, false, false);
                    p.hole = Some(elektrownia::plant::Break::Loop(0.05));
                }
                "full" => app.full = Some(false),
                "drawer" => input.touch = true,
                "menu" => app.menu = true,
                "save" => app.save(),
                "rise" => app.run.as_mut().unwrap().plant.rise = num(1) > 0.0,
                "remind" => app.remind(),
                "chapter" => app.chapter = Some(num(1) as usize),
                "close" => app.menu = false,
                // Bez dymka na gorze.
                "hush" => app.message = None,
                "en" => elektrownia::tr::set_english(true),
                "speed" => app.run.as_mut().unwrap().speed = num(1),
                // Jaka czesc zapasu zostala w zbiornikach wtrysku.
                "tank" => for l in &mut app.run.as_mut().unwrap().plant.backup.lines { l.left = num(1) as f64 },
                // Ile razy wiecej wody w zbiorniku reaktora albo wytwornicy.
                "water" => app.run.as_mut().unwrap().plant.vessel.m *= num(1) as f64,
                "scram" => app.run.as_mut().unwrap().plant.trip(Trip::Manual),
                "rod" => {
                    let r = app.run.as_mut().unwrap();
                    r.plant.auto = c.get(2).is_none();
                    r.plant.eject(num(1) as f64);
                }
                "heat" => app.run.as_mut().unwrap().plant.heat_set = num(1) as f64,
                "watts" => {
                    let p = &mut app.run.as_mut().unwrap().plant;
                    p.dial(true);
                    p.target = num(1) as f64;
                }
                "tmi" => app.run.as_mut().unwrap().three_mile(),
                "fuku" => app.run.as_mut().unwrap().fukushima(),
                // Stop lezy juz na dnie kadluba, a wodor sie wypalil; "burnout wodor": gaz czeka jeszcze na iskre.
                "burnout" => {
                    let p = &mut app.run.as_mut().unwrap().plant;
                    let gas = c.len() > 1;
                    (p.slag, p.slag_t, p.wall, p.fallen, p.burned) = (0.8, 2600.0, 0.0, true, !gas);
                    if gas { (p.eaten, p.hydrogen) = (0.001, 0.2 * p.spec.zirc * p.spec.house) }
                    p.trip(Trip::Manual);
                    while p.holed == 0.0 && p.time < 7200.0 { p.run(1.0) }
                }
                "rocketfire" => app.run.as_mut().unwrap().plant.kindle(),
                "allrods" => app.run.as_mut().unwrap().plant.eject_all(),
                "blow" => app.run.as_mut().unwrap().plant.blow = true,
                "trucks" => app.run.as_mut().unwrap().plant.trucks = true,
                // Czas modelu do przodu bez rysowania.
                "skip" => app.run.as_mut().unwrap().plant.run(num(1) as f64),
                // Chwila z uwagi gracza: "state projekty/uwagi/uwaga-001.json". A "remark" otwiera pisanie nowej.
                "state" => app.recall(&std::fs::read_to_string(&c[1]).expect("uwaga")).expect("stan"),
                "remark" => app.remark(),
                // Az stop przebije dno: "until dno", albo az wybuchnie wodor: "until wodor".
                "until" => {
                    let p = &mut app.run.as_mut().unwrap().plant;
                    let end = p.time + 12.0 * 3600.0;
                    while p.time < end && !(if c[1] == "dno" { p.fallen } else { p.exploded || p.popped }) { p.run(1.0) }
                }
                "drain" => app.run.as_mut().unwrap().plant.hole = Some(Break::Drain(num(1) as f64, 0.0)),
                "crack" => {
                    let p = &mut app.run.as_mut().unwrap().plant;
                    (p.ruptured, p.hole) = (true, Some(if p.spec.primary.is_some() { Break::Loop(0.3) } else { Break::Water(0.02 * p.spec.area) }));
                }
                "hatch" => app.run.as_mut().unwrap().plant.hatch = true,
                // Prety recznie do tej glebokosci; z drugim slowem takze bez zabezpieczen.
                "rods" => {
                    let r = app.run.as_mut().unwrap();
                    (r.plant.auto, r.plant.guard, r.rods_goal) = (false, c.len() < 3, num(1) as f64);
                }
                "night" => app.run.as_mut().unwrap().night(),
                "off" => {
                    let p = &mut app.run.as_mut().unwrap().plant;
                    match c[1].as_str() {
                        "feed" => p.feed_on = false,
                        "cooling" => p.cooling_set = 0.0,
                        "injection" => p.injection_ok = false,
                        "relief" => p.relief_ok = false,
                        "auto" => p.auto = false,
                        "turbine" => p.stop_turbine("Turbina odcięta ręcznie"),
                        x => panic!("{x}"),
                    }
                }
                "break" => {
                    let role = match c[1].as_str() {
                        "main" => Role::Main,
                        "feed" => Role::Feed,
                        "bleed" => Role::Bleed,
                        "cold" => Role::Cold,
                        "exhaust" => Role::Exhaust,
                        "cross" => Role::Cross,
                        "pool" => Role::PoolOut,
                        "poolin" => Role::PoolIn,
                        "hot" => Role::HotLeg,
                        "loop" => Role::ColdLeg,
                        "relief" => Role::Relief,
                        x => panic!("{x}"),
                    };
                    // Srodek najdluzszego poziomego odcinka pierwszej rury. "main 2" to druga taka rura, liczac od zrodla.
                    let which = c.get(2).map_or(1, |n| n.parse::<usize>().unwrap());
                    let p = app.plan.pipes.iter().filter(|p| app.check.role(p.id).0 == role).nth(which - 1).expect("rura");
                    let pts = app.plan.path(p);
                    let s = pts.windows(2).max_by(|a, b| (a[0][0] - a[1][0]).abs().total_cmp(&(b[0][0] - b[1][0]).abs())).unwrap();
                    let at = [(s[0][0] + s[1][0]) / 2.0, (s[0][1] + s[1][1]) / 2.0];
                    let id = p.id;
                    app.run.as_mut().unwrap().burst(at, [0.0, -1.0], id, &app.check, &app.plan, if role == Role::PoolIn { 3.95 } else { 4.8 });
                }
                "tool" => app.tool = match c[1].as_str() {
                    "pipe" => Tool::Pipe,
                    "select" => Tool::Select,
                    k => Tool::Place(kind(k)),
                },
                "rupture" => app.breaking = true,
                "move" => input.mouse = app.screen([num(1), num(2)], w as f32, h as f32),
                "mouse" => input.mouse = [num(1), num(2)],
                "click" | "down" => {
                    if c.len() > 2 { input.mouse = app.screen([num(1), num(2)], w as f32, h as f32) }
                    input.pressed = true;
                    input.left = c[0] == "down";
                    input.released = c[0] == "click";
                    input.tap = input.released;
                }
                // Klikniecie w to, co podswietla samouczek; na suwaku trzeba podac, jak daleko od lewej, a potem "up".
                "lit" => {
                    let r = app.spot.expect("nic nie jest podswietlone");
                    input.mouse = [r[0] + r[2] * if c.len() > 1 { num(1) } else { 0.5 }, r[1] + r[3] / 2.0];
                    (input.pressed, input.left, input.released) = (true, c.len() > 1, c.len() == 1);
                    input.tap = input.released;
                }
                "ask" => app.lesson.as_mut().unwrap().asked = true,
                "up" => (input.left, input.released) = (false, true),
                "press" => input.pressed = true,
                "wheel" => input.wheel = num(1),
                "key" => input.keys.push(match c[1].as_str() {
                    "flip" => Key::F,
                    "delete" => Key::Delete,
                    "esc" => Key::Escape,
                    x => panic!("{x}"),
                }.into()),
                "plan" => println!("{}", app.plan.save()),
                "shot" => shots.push(c[1..].join(" ")),
                "where" => for i in &app.plan.items {
                    let b = i.bounds();
                    let (p, q) = (app.screen([b[0], b[1]], w as f32, h as f32), app.screen([b[2], b[3]], w as f32, h as f32));
                    println!("{:?} {} {:.0} {:.0} {:.0} {:.0}", i.kind, i.id, p[0], p[1], q[0], q[1]);
                },
                // Odwraca element w poziomie.
                "flip" => {
                    let i = app.plan.first(kind(&c[1])).unwrap().id;
                    let i = app.plan.item_mut(i).unwrap();
                    i.flip = !i.flip;
                    app.check = app.plan.check();
                }
                "log" => {
                    let p = &app.run.as_ref().unwrap().plant;
                    println!("{:.1} s: {:.0} MWt {:.0} MWe {:.1} bar, wyciek {:.0} kg/s, obudowa {:.2} bar, poziom {:.2}, sucho {:.0} C, H2 {:.0} kg, pokrywa {:.1} m, {:?}", p.time, p.power(), p.electric, p.vessel.s.p, p.leak, p.containment, p.level(), p.dry, p.hydrogen, p.lid[0], p.events);
                }
                x => panic!("nieznane polecenie {x}"),
            }
        }
        let t0 = std::time::Instant::now();
        app.flow(1.0 / fps as f32);
        wet += t0.elapsed().as_secs_f32() * 1000.0;
        let frame = app.frame(&input, w as f32, h as f32, 1.0 / fps as f32);
        slow = slow.max(t0.elapsed().as_secs_f32() * 1000.0);
        most = most.max(app.paint().shapes.len());
        for (s, v, r) in app.sounds.drain(..) {
            mix.play(s, v, r);
        }
        mix.target = app.loops;
        let last = f + 1 == frames;
        if still && !last && shots.is_empty() {
            // Gaz narasta z klatki na klatke, wiec trzeba go liczyc takze przed zrzutem.
            if app.paint().world.is_some() {
                let t0 = std::time::Instant::now();
                press.draw(app.paint(), &frame, &tex.create_view(&Default::default()));
                press.device.poll(wgpu::Maintain::Wait);
                spent.push(t0.elapsed().as_secs_f32() * 1000.0);
            }
            continue;
        }
        if !still {
            for _ in 0..SR / fps {
                sound.extend(((mix.sample() * 32000.0) as i16).to_le_bytes());
            }
        }
        if let Some(to) = app.snap.take() {
            let data = press.shoot(app.paint(), &frame);
            elektrownia::store::picture(&to, w, h, &data).expect("zrzut");
        }
        press.draw(app.paint(), &frame, &tex.create_view(&Default::default()));
        let mut e = press.device.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(
            tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } },
            tex.size(),
        );
        press.queue.submit([e.finish()]);
        buf.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("mapowanie"));
        press.device.poll(wgpu::Maintain::Wait);
        let data: Vec<u8> = buf.slice(..).get_mapped_range().chunks(row as usize).flat_map(|r| r[..w as usize * 4].to_vec()).collect();
        buf.unmap();
        n += 1;
        if let Some(e) = &mut enc {
            e.stdin.as_mut().unwrap().write_all(&data).unwrap();
        } else if last {
            save(&data, &out);
            if a.iter().any(|x| x == "--procesor") {
                let mut soft = elektrownia::soft::Soft::default();
                let t0 = std::time::Instant::now();
                for _ in 0..10 { soft.draw(app.paint(), &frame); }
                println!("procesor rysuje klatke {:.1} ms, {:?}", t0.elapsed().as_secs_f32() * 100.0, soft.size);
                let [w, h] = soft.size;
                elektrownia::store::picture(std::path::Path::new(&out.replace(".png", "-procesor.png")), w as u32, h as u32, &soft.rgba).expect("zrzut");
            }
        }
        for s in shots { save(&data, &s) }
    }
    println!("{n} klatek w {:.1} s, najwiecej {most} ksztaltow, najwolniejsza klatka {slow:.1} ms, woda srednio {:.1} ms", start.elapsed().as_secs_f32(), wet / frames as f32);
    if !spent.is_empty() {
        spent.sort_by(f32::total_cmp);
        println!("karta rysuje klatke {:.2} ms (mediana), {:.2} ms (co dziesiata szybciej)", spent[spent.len() / 2], spent[spent.len() / 10]);
    }
    if let Some(mut e) = enc {
        drop(e.stdin.take());
        assert!(e.wait().unwrap().success());
        let pcm = format!("{out}.pcm");
        std::fs::write(&pcm, sound).unwrap();
        let ok = Command::new("ffmpeg")
            .args(["-v", "error", "-y", "-i", &tmp, "-f", "s16le", "-ar", &SR.to_string(), "-ac", "1", "-i", &pcm])
            .args(["-c:v", "copy", "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart", "-shortest", &out])
            .status()
            .unwrap();
        assert!(ok.success());
        std::fs::remove_file(tmp).unwrap();
        std::fs::remove_file(pcm).unwrap();
    }
}
