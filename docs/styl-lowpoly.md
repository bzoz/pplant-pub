# Low-poly: widok 3D w barwach rysunku 2D

Elektrownia z oszczędnych brył o płaskich ściankach, w kolorach i o zmierzchu z realistycznego widoku 2D. Włącza się dopiskiem w adresie: **`?styl=lowpoly`** (na przykład `vr/?n=1&styl=lowpoly&pora=zmierzch`). Bez dopisku nic się nie zmienia.

**Skąd się wzięło.** Pierwsza próba, schodkowe klocki, wyglądała zbyt kanciasto. Autor wybrał low-poly 30.12.2026, a klocki zostały usunięte. Ostatni commit, w którym są, to `a84b0e2`.

## Co jest zrobione

- **Z zewnątrz:** makieta w terenie i spacer przed budynkiem, trzy pory dnia. Zmierzch ma niebo, księżyc i kolory z rysunku, ciepłe lampy pod okapami i świecące okna.
- **Cały spacer po PWR:** kopuła, sterownia, hala basenu, śluza, korytarz i hala turbin z galerią i dołem. Przejście przez drzwi nie zmienia stylu.
- **Sterownia:** zegary, cyfry, napisy, ekrany i mapa prętów są gładkie i ostre jak zwykle. Oszczędne są ściany, podłoga, sufit, meble i obudowy.
- **Awarie w środku:** para, mgła, deszcz zraszaczy, ogień, dym, iskry, sadza i stopiony rdzeń w misie. Sterują nimi te same liczby z gry co w zwykłym wyglądzie. Nie ma żadnego nowego burzenia.
- **Inne elektrownie:** styl działa we wszystkich ich salach, także w odbitych. Barwy dobrane ręcznie mają tylko sale PWR, a część farb w cudzych halach reaktorów jest przeliczana ogólną regułą. Statek nie ma spaceru, tak jak w zwykłym wyglądzie.

## Jak to działa

| Plik w `web/vr/lowpoly/` | Co robi |
|---|---|
| `lowpoly.js` | wejście do stylu i liczba boków brył na zewnątrz |
| `boki.js` | wybór punktów łuku, które zostają |
| `paleta.js` | farby, pory dnia, barwy nieba, latarnie i lampy pod okapem, przepisane z `src/day.rs` i `src/real.wgsl` |
| `obraz.js` | poświata wokół lamp |
| `cienie.js` | shadery z zewnątrz: niebo (także telefonu), ziemia, woda, las, bryły; wspólny szum z trójkątów |
| `teren.js` | teren, skarpa, drzewa i para nad chłodnią |
| `sale.js` | sale: rzadsza siatka, barwy (`BARWY`), farby, rdza, mgła i woda w basenie |
| `sterownia.js` | ściany i meble sterowni |
| `efekty.js` | para, deszcz, ogień, iskry, sadza i stopiony rdzeń |

Zwykły kod nie zna szczegółów stylu: pyta `web/vr/styl.js`, a ten bez dopisku oddaje puste `K`.

- **Bryły:** rura ma 8 boków (cienka 6), zbiornik 12, największe okrągłe budowle 16–20, a kolanko to kilka prostych odcinków. Schodków nie ma, także udawanych.
- **Światło:** niczego nie trzeba wypiekać od nowa. Wierzchołki i ich miejsca na mapie światła zostają, siatka łączy tylko co któryś z nich, więc suma w `spis.json` się zgadza. Płaską normalną i jasność ścianki liczy shader.
- **Nowa bryła sali** działa od razu, bo w kodzie nie ma wymiarów. Sprawdziło się to przy nowym korytarzu i nowej hali turbin. Nową farbę dopisuje się do `BARWY`; bez tego kolor przelicza ogólna reguła.
- **Odbite sale** (skala ujemna): normalna ścianki powstaje z położenia względem oka, więc odbicie jej nie odwraca. Kłęby pary i dymu są zamkniętymi bryłami i pokazują tylko przód, a three.js sam pilnuje, która strona to przód.
- **Rdza** jest tylko w pasie 1–6 cm od krawędzi, spawu albo kołnierza, a z daleka znika. Czarne listwy, guma i stal pod wodą nie rdzewieją.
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

- **3840×2160** (jedno wczytanie): sale 0,8–1,4 ms, awaria w kopule do 1,3 ms, z zewnątrz do 2,3 ms. Zwykły wygląd z zewnątrz ma do 1,4 ms.
- **Pamięć karty** po obejściu wszystkich sal: 665 → 611 MB (bufory 63 → 51, faktury 571 → 425, obraz 32 → 134). W 3840×2160 jest odwrotnie, 665 → 983 MB, bo obraz z poświatą zajmuje 443 MB.
- **Wejście do środka:** 1,1 → 1,4 s. Pierwsze wczytanie strony trwa tyle samo.
- **Pobieranie:** +102 KB przed spakowaniem, żadnych nowych obrazków.
- **Migotanie** przy powolnym obrocie głowy (ile punktów skacze tam i z powrotem): korytarz 0,41 → 0,23%, hala 0,3–1,6 → 0,1–0,8%, sterownia 0,9–1,7 → 0,9–1,4%, śluza 0,22 → 0,12%, kopuła 0,1–1,6 → 0,0–0,8%, teren 6,8 → 0,3%. Tylko przy wejściu do basenu jest podobnie, 0,55 → 0,65%.

## Czy zwykły wygląd jest nietknięty

Tak. Porównany z gałęzią `spacer-uklad` (`ae89db0`) po wejściu do wszystkich sal PWR: 158 tekstów shaderów i 48 siatek na komputerze oraz 100 i 6 w trybie telefonu, żadnej różnicy. Z nowych plików pobiera się tylko `styl.js`. Zdjęcia siedmiu miejsc różnią się najwyżej ruchem wody i wskazówek.

## Telefon i gogle

- **Telefon** sprawdzony tylko jako udawany (`?tryb=telefon`, procesor zwolniony 4 razy): sale i widok z zewnątrz działają bez błędów, a niebo ma barwy stylu. Poświaty nie ma. Trójkąty: hala 155 → 115 tys., kopuła 150 → 107 tys., teren 177 → 189 tys.
- Na pierwszych stopniach wczytywania makietę rysuje prosty shader z `soft.js`: nie ma tam wody w rurach, a przekroje są czerwone.
- **Gogle** nie były sprawdzane. Poświata jest w nich wyłączona.

## Znane braki

- Barwy w halach reaktorów innych elektrowni nie są dobrane ręcznie.
- W gęstej mgle napisy malowane na zbiornikach (na przykład „WP-1”) znikają szybciej niż w zwykłym wyglądzie. Tabliczki są czytelne.
- Rozerwana turbina ma przy napisie „NP-1” mały czarny ślad.
- Drzwi w korytarzu po zaniku zasilania są jaśniejsze od ścian, a ościeże drzwi wytwornicy pary jest kropkowane. Oba ślady są też w zwykłym wyglądzie i biorą się z wypieczonego światła.
- W elektrowni z turbiną po lewej tabliczka „Misa na stopiony rdzeń” jest odbita jak w lustrze. W zwykłym wyglądzie też: `zNapisami` w `wnetrza/zniszczenia.js` nie zamienia stron napisu, a `pokoj.js` to robi.
- Nie ma przełącznika w menu, działa tylko adres.
- Raz na kilkadziesiąt uruchomień próbnych padła karta Chrome z low-poly („Target crashed”), przy ruchu kamery na zewnątrz. W 54 następnych przebiegach już się to nie powtórzyło i przyczyna jest nieznana.
- Niesprawdzone: prawdziwy telefon, gogle, słabsza karta, przeglądarki inne niż Chrome i widok 3D włączany w samej grze (`live.js`) z tym dopiskiem.
- Zdjęcia „obecnie | low-poly”: `target/lowpoly-zdjecia/porownanie-*.png` (nie są w repozytorium).
