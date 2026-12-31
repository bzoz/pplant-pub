# Low-poly: widok 3D w barwach rysunku 2D

Elektrownia z oszczędnych brył o płaskich ściankach, w kolorach i o zmierzchu z realistycznego widoku 2D. Włącza się przyciskiem **„Wygląd: low-poly”** w widoku 3D, w spacerze i w grze albo dopiskiem w adresie: **`?styl=lowpoly`** (na przykład `vr/?n=1&styl=lowpoly&pora=zmierzch`). Od wersji 0.4.3 to wygląd domyślny. Zwykły włącza przycisk **„Wygląd: zwykły”** albo `?styl=zwykly`.

**Skąd się wzięło.** Pierwsza próba, schodkowe klocki, wyglądała zbyt kanciasto. Autor wybrał low-poly 30.12.2026, a klocki zostały usunięte. Ostatni commit, w którym są, to `a84b0e2`.

## Co jest zrobione

- **Z zewnątrz:** makieta w terenie i spacer przed budynkiem, trzy pory dnia. Zmierzch ma niebo, księżyc i kolory z rysunku, ciepłe lampy pod okapami i świecące okna.
- **Cały spacer po PWR:** kopuła, sterownia, hala basenu, śluza, korytarz i hala turbin z galerią i dołem. Przejście przez drzwi nie zmienia stylu.
- **Sterownia:** zegary, cyfry, napisy, ekrany i mapa prętów są gładkie i ostre jak zwykle. Oszczędne są ściany, podłoga, sufit, meble i obudowy.
- **Awarie w środku:** para, mgła, deszcz zraszaczy, ogień, dym, iskry, sadza i stopiony rdzeń w misie. Sterują nimi te same liczby z gry co w zwykłym wyglądzie. Nie ma żadnego nowego burzenia.
- **Inne elektrownie:** styl działa we wszystkich ich salach, także w odbitych. Barwy dobrane ręcznie mają tylko sale PWR, a część farb w cudzych halach reaktorów jest przeliczana ogólną regułą. Statek nie ma spaceru, tak jak w zwykłym wyglądzie.

## Przełącznik

| Gdzie | Przyciski „Wygląd: zwykły” i „Wygląd: low-poly” |
|---|---|
| strona widoku 3D, także z programu na PC | w panelu, pod „Wczytaj plik z gry”; na telefonie po rozwinięciu panelu |
| spacer | na końcu okna „Miejsca” |
| gra w przeglądarce, widok 3D | w karcie „Kamera” |

- **Po zmianie zostaje:** elektrownia z awarią i czasem, pauza, pora dnia, przekroje, kamera, a w spacerze miejsce i kierunek patrzenia. W grze czas biegnie dalej, a na chwilę wczytywania widać rysunek 2D.
- **Wybór** pamięta przeglądarka (`elektrownia-styl`), wspólnie dla gry i strony. Program na PC podaje stronę za każdym razem z innego portu, więc na własnym komputerze pamięta ją też ciasteczko. `?styl=` ma pierwszeństwo, a kliknięcie usuwa go z adresu. Skrypty, które mierzą lub wypiekają sale, dopisują `?styl=zwykly`, bo światło liczy się dla zwykłych brył.
- **Styl czyta się raz**, przy wczytaniu modułów. Strona odkłada stan w `sessionStorage` (`elektrownia-powrot`, ważny minutę, czytany raz) i wczytuje się od nowa. Gra nie może się przeładować, więc bierze drugi zestaw modułów spod adresu `/%76r/`: serwer podaje te same pliki, a dla przeglądarki to inne moduły. Obrazy i `three` są wspólne.
- **Nowy moduł z obrazkiem** ma go brać przez `skad(plik, import.meta.url)` ze `styl.js`, bo inaczej gra pobierze go dwa razy.

## Jak to działa

| Plik w `web/vr/lowpoly/` | Co robi |
|---|---|
| `lowpoly.js` | wejście do stylu i liczba boków brył na zewnątrz |
| `boki.js` | wybór punktów łuku, które zostają |
| `paleta.js` | farby, pory dnia, barwy nieba, latarnie i lampy pod okapem, przepisane z `src/day.rs` i `src/real.wgsl` |
| `obraz.js` | poświata wokół lamp |
| `cienie.js` | shadery z zewnątrz: niebo, ziemia, woda, las, bryły; wspólny szum z trójkątów; osobno bryły, niebo i ziemia telefonu (`brylaTelefonu`, `prosto`) |
| `teren.js` | teren, skarpa, drzewa i para nad chłodnią |
| `sale.js` | sale: rzadsza siatka, barwy (`BARWY`), farby, rdza, mgła i woda w basenie |
| `sterownia.js` | ściany i meble sterowni |
| `efekty.js` | para, deszcz, ogień, iskry, sadza i stopiony rdzeń |

Zwykły kod nie zna szczegółów stylu: pyta `web/vr/styl.js`, a ten w zwykłym wyglądzie oddaje puste `K`. Wybór gracza czyta i zapisuje `web/vr/wybor.js`.

- **Bryły:** rura ma 8 boków (cienka 6), zbiornik 12, największe okrągłe budowle 16–20, a kolanko to kilka prostych odcinków. Schodków nie ma, także udawanych.
- **Światło:** niczego nie trzeba wypiekać od nowa. Wierzchołki i ich miejsca na mapie światła zostają, siatka łączy tylko co któryś z nich, więc suma w `spis.json` się zgadza. Płaską normalną i jasność ścianki liczy shader.
- **Jasność sal** (`nastroj`, `przygas` i `zywo` w `sale.js`): cień dostaje więcej światła niż plama pod lampą, farba z bliska dochodzi najwyżej do 85% bieli, a barwy są nasycone przed światłem. Ekspozycja się nie zmieniła, więc lampy i ekrany się nie przepalają. Boki rur i zbiorników zwrócone w różne strony mają różną jasność także w świetle rozproszonym (`scianka`).
- **Nowa bryła sali** działa od razu, bo w kodzie nie ma wymiarów. Sprawdziło się to przy nowym korytarzu i nowej hali turbin. Nową farbę dopisuje się do `BARWY`; bez tego kolor przelicza ogólna reguła.
- **Odbite sale** (skala ujemna): normalna ścianki powstaje z położenia względem oka, więc odbicie jej nie odwraca. Kłęby pary i dymu są zamkniętymi bryłami i pokazują tylko przód, a three.js sam pilnuje, która strona to przód.
- **Rdza** jest tylko w pasie 1–6 cm od krawędzi, spawu albo kołnierza, a z daleka znika. Czarne listwy, guma i stal pod wodą nie rdzewieją, a w kosmosie nie rdzewieje nic (`uRdza`). Silnik statku ma barwy schematu: wnętrze zbiornika jest niebieskie jak wodór, a osłona szara.
- **Kłęby** to nieprzezroczyste bryły, które rosną i kurczą się zamiast się rozpływać. Najrzadsze mgiełki nie są rysowane, bo wyglądały jak szklane kule. W parze kałuże przestają odbijać okna.

## Pomiary

RTX 5080, Chrome, Vulkan, PWR o zmierzchu, 1920×1080, mediana z trzech wczytań. Czas to cała klatka bez czekania na ekran.

| Miejsce | Czas: zwykły → low-poly | Trójkąty: zwykły → low-poly |
|---|---|---|
| makieta z przodu | 0,60 → 0,87 ms | 216 → 339 tys. |
| spacer przed budynkiem | 0,57 → 0,83 ms | 233 → 350 tys. |
| korytarz | 0,22 → 0,35 ms | 10 → 9 tys. |
| hala, przy turbinie | 0,33 → 0,51 ms | 215 → 157 tys. |
| hala, z galerii | 0,34 → 0,57 ms | 167 → 127 tys. |
| hala, pod turbiną | 0,30 → 0,47 ms | 183 → 130 tys. |
| sterownia | 0,40 → 0,53 ms | 107 → 101 tys. |
| basen, z mostu | 0,25 → 0,45 ms | 55 → 46 tys. |
| śluza | 0,22 → 0,40 ms | 4 → 2 tys. |
| kopuła, przy wejściu | 0,32 → 0,47 ms | 174 → 113 tys. |
| kopuła, przy pokrywie | 0,28 → 0,50 ms | 142 → 88 tys. |
| kopuła, przy pompach | 0,26 → 0,42 ms | 121 → 81 tys. |
| kopuła, awaria (para, deszcz, stopiony rdzeń) | 0,39 → 0,56 ms | 174 → 121 tys. |

- **Jasność** (20 ujęć sal, przed rozjaśnieniem → po): średnia 83 → 120 z 255, najciemniejsze 10% 44 → 78, nasycenie 29 → 30%, przepalone 0,25 → 0,21%, różnica jasności sąsiednich ścianek 3,5 → 3,9. Ta ostatnia lekko spadła w śluzie, basenie, przy pokrywie reaktora i w deszczu.
- **Pamięć przy ruchu** (minuta krążenia kamery, 12 zmian elektrowni i 3 awarie): karta 614 → 606 MB, JavaScript 40 → 43 MB, bufory i faktury bez zmian. W zwykłym wyglądzie 656 → 664 i 52 → 55 MB.
- **Przełączanie w grze:** sześć zmian z zewnątrz 92 → 94 MB JavaScriptu, sześć ze spaceru 172 → 188 MB. Pamięć karty nie rośnie.
- **3840×2160** (jedno wczytanie): sale 0,8–1,4 ms, awaria w kopule do 1,3 ms, z zewnątrz do 2,3 ms. Zwykły wygląd z zewnątrz ma do 1,4 ms.
- **Pamięć karty** po obejściu wszystkich sal: 665 → 611 MB (bufory 63 → 51, faktury 571 → 425, obraz 32 → 134). W 3840×2160 jest odwrotnie, 665 → 983 MB, bo obraz z poświatą zajmuje 443 MB.
- **Wejście do środka:** 1,1 → 1,4 s. Pierwsze wczytanie strony trwa tyle samo.
- **Pobieranie:** +102 KB przed spakowaniem, żadnych nowych obrazków.
- **Migotanie** przy powolnym obrocie głowy (ile punktów skacze tam i z powrotem): korytarz 0,41 → 0,23%, hala 0,3–1,6 → 0,1–0,8%, sterownia 0,9–1,7 → 0,9–1,4%, śluza 0,22 → 0,12%, kopuła 0,1–1,6 → 0,0–0,8%, teren 6,8 → 0,3%. Tylko przy wejściu do basenu jest podobnie, 0,55 → 0,65%.

## Czy zwykły wygląd jest nietknięty

Tak. Porównany z gałęzią `spacer-uklad` (`ae89db0`) po wejściu do wszystkich sal PWR: 158 tekstów shaderów i 48 siatek na komputerze oraz 100 i 6 w trybie telefonu, żadnej różnicy. Z nowych plików pobierają się tylko `styl.js` i `wybor.js`. Zdjęcia siedmiu miejsc różnią się najwyżej ruchem wody i wskazówek.

Po dodaniu przełącznika porównany jeszcze raz, z gałęzią `noc-29` (0.4.2): PWR z sześcioma salami (157 tekstów shaderów na komputerze, 80 w trybie telefonu) oraz BWR i basen z zewnątrz (po 63), razem z siatkami. Żadnej różnicy.

## Telefon i gogle

- **Telefon** sprawdzony tylko jako udawany (`?tryb=telefon`, procesor zwolniony 4 razy): sale i widok z zewnątrz działają bez błędów, a niebo ma barwy stylu. Poświaty nie ma. Trójkąty: hala 155 → 115 tys., kopuła 150 → 107 tys., teren 177 → 189 tys.
- **Bryły telefonu** mają te same farby, słupy, lamperie, przekroje i rury w barwach mediów co komputer, ale rysuje je mały shader bez faktur (`brylaTelefonu`). Dotyczy to wszystkich stopni wczytywania, widoku z zewnątrz i spaceru po modelu razem z pomostami. Plamy farby i rdza są z jednego obrazka 256 × 256, który liczy procesor (`plamy` w `soft.js`).
- **Nic nie jest czarne.** Spód belki, sufit i ściana bez lampy dostają stałe światło (`vBake` w `wierzcholkiTelefonu`), a jego siła zależy od tego, dokąd patrzy ścianka.
- **Telefon nie wczytuje tego, czego low-poly nie pokazuje:** faktur betonu i blachy, zdjęć nieba, trawy i drzew, a w starych salach 15 z 16 arkuszy (zostaje krata).
- **Na telefonie nie ma:** poświaty wokół lamp, winiety, jaśniejszej krawędzi przekroju i stożków światła pod lampami ściennymi w nocy. Kropel, iskier i kłębów pary jest mniej.
- **Pułapka:** telefon miesza przezroczystość od razu w barwach ekranu, a komputer w świetle. Woda i para mają więc w `zbiornik` osobne zakończenie (`wprost`), bo bez niego rzadka para robi się biała.

| Telefon udawany (Chrome 360 × 780, procesor zwolniony 4 razy) | przed | po |
|---|---|---|
| pamięć grafiki z zewnątrz, PWR | 57 MB | 29 MB |
| pamięć grafiki w spacerze: PWR / RBMK / stare sale BWR | 70 / 67 / 128 MB | 42 / 39 / 79 MB |
| tekstur z zewnątrz / w spacerze po PWR | 16 / 18 | 11 / 13 |
| pobrane na starcie | 5,9 MB | 4,9 MB |
| cała klatka, średnio z 8 miejsc PWR | 2,66 ms | 2,67 ms |
| wejście do spaceru: PWR / stare sale BWR | 0,45 / 4,9 s | 0,45 / 3,7 s |

Sama karta w obrazie 36 razy większym: od 25% szybciej (obudowa PWR) do 8% wolniej (beton z bliska, brama). To karta komputera, a nie telefonu.
- **Samodzielne gogle** rysują las z tych samych brył, ale każde drzewo ma tylko trójkąty swojego gatunku, a sektory poza kadrem i za ścianą odpadają (`sito.js`, opis w [vr.md](vr.md#samodzielne-gogle)).
- **Gogle** nie były sprawdzane. Poświata jest w nich wyłączona.

## Spacer po modelu

PWR i RBMK mają w low-poly jaśniejsze barwy wody, pary, prętów i grafitu, dobrane do schematu 2D (`uJasno` w `fluid.js` i `lowpoly/cienie.js`). Zwykły wygląd ma ten sam układ, napisy i żółte pręty, ale reszty barw nie dostrajano. Wnętrze chłodni (`komin.js`) wygląda w obu prawie tak samo; low-poly ma mniej ścian w kominie, każdą w trochę innym odcieniu betonu. Opis jest w [vr.md](vr.md#spacer-po-tym-samym-modelu).

## Znane braki

- Barwy w halach reaktorów innych elektrowni nie są dobrane ręcznie.
- W gęstej mgle napisy malowane na zbiornikach (na przykład „WP-1”) znikają szybciej niż w zwykłym wyglądzie. Tabliczki są czytelne.
- Rozerwana turbina ma przy napisie „NP-1” mały czarny ślad.
- Drzwi w korytarzu po zaniku zasilania są jaśniejsze od ścian, a ościeże drzwi wytwornicy pary jest kropkowane. Oba ślady są też w zwykłym wyglądzie i biorą się z wypieczonego światła.
- W goglach nie ma przełącznika. Wygląd wybiera się przed ich założeniem.
- Raz na kilkadziesiąt uruchomień próbnych padła karta Chrome z low-poly („Target crashed”), przy ruchu kamery na zewnątrz. W 68 następnych przebiegach już się to nie powtórzyło. Pamięć nie rośnie, w klatce nie powstają materiały ani tekstury, a przyczyna jest nieznana.
- Niesprawdzone: prawdziwy telefon (także low-poly bez faktur), gogle, słabsza karta, przeglądarki inne niż Chrome i gra rysowana przez WebGPU (sprawdzona na WebGL 2).
- Zdjęcia w `target/lowpoly-zdjecia/` (nie są w repozytorium): `porownanie-*.png` „zwykły | low-poly” sprzed rozjaśnienia, `jasnosc-*.png` „przed | po” i `przelacznik-*.png`.
