# Program gracza

Gracz steruje elektrownią programem w Pythonie. Język rozumie sama gra (`src/script.rs`), bez dodatkowych bibliotek, a `src/pilot.rs` sadza program za sterami. Strona programu jest obok automatyki: Automatyka → Program.

```python
def krok(e):
    e.moc_zadana = e.zapotrzebowanie / e.pelna_moc
```

Gra woła `krok(e)` raz na sekundę modelu. Angielska nazwa to `step(e)`. Obie wersje językowe działają zawsze, niezależnie od języka gry.

## Co widać w `e`

Program dostaje te same liczby co pulpit. Gdy czujnik kłamie, kłamie też programowi.

| po polsku | po angielsku | co to jest |
|---|---|---|
| `moc_zadana` | `target` | nastawa mocy, od 0.05 do 1; można ją ustawić |
| `moc` | `power` | prąd [MW]; na okręcie moc śruby, w basenie ciepło |
| `zapotrzebowanie` | `demand` | ile chce miasto [MW]; poza dyżurem tyle, ile `pelna_moc`, a przy dwóch blokach tyle, ile zostaje po odjęciu prądu z drugiego |
| `pelna_moc` | `full_power` | `moc` tej elektrowni przy nastawie 1 [MW] |
| `moc_reaktora` | `reactor_power` | ciepło z rdzenia [MW] |
| `czas` | `time` | sekundy od początku |
| `poziom` | `level` | poziom wody [m] |
| `cisnienie` | `pressure` | ciśnienie w reaktorze [bar] |
| `proznia` | `vacuum` | ciśnienie w skraplaczu [kPa] |
| `temperatura_paliwa` | `fuel_temperature` | najgorętsze paliwo [°C]; w HTR najgorętsza kula |
| `prety` | `rods` | jak głęboko są pręty, od 0 do 1 |
| `para`, `woda` | `steam`, `feedwater` | przepływ pary i wody zasilającej [kg/s] |
| `obejscie` | `bypass` | otwarcie obejścia turbiny, od 0 do 1 |
| `siec`, `scram` | `grid`, `scram` | prawda albo fałsz |
| `obieg` | `circulation` | obroty pompy obiegowej albo dmuchawy helu, od 0 do 1; przełącznik pompy pokazuje je w % |
| `dawka` | `dose` | promieniowanie na zewnątrz [µSv/h] |

Te wskaźniki są tylko w niektórych reaktorach:

| po polsku | po angielsku | co to jest | gdzie |
|---|---|---|---|
| `dawka_w_obudowie` | `dose_inside` | promieniowanie w obudowie [µSv/h] | z obudową bezpieczeństwa |
| `skazona_para` | `contaminated_steam` | miernik „skażona para” przy wytwornicy, prawda albo fałsz | z wytwornicą: PWR, CANDU, HTR |
| `stabilizator` | `pressurizer` | woda w stabilizatorze, od 0 do 1 | PWR, CANDU |
| `grzalki`, `prysznic` | `heaters`, `spray` | czy świeci się ten przycisk na karcie stabilizatora | PWR, CANDU |
| `bor`, `bor_zadany` | `boron`, `boron_target` | stężenie boru i jego nastawa [ppm]; nastawę, od 0 do 2500, można ustawić | PWR z borem |
| `moderator` | `moderator` | woda w zbiorniku moderatora, od 0 do 1 | CANDU |
| `temperatura_moderatora` | `moderator_temperature` | temperatura moderatora [°C] | CANDU |
| `hel` | `helium` | ile helu zostało, od 0 do 1; na pulpicie jest pod „Skąd ta liczba?” przy ciśnieniu | HTR |

## Czym program rusza

| po polsku | po angielsku | co można wpisać |
|---|---|---|
| `moc_zadana` | `target` | liczba od 0.05 do 1 |
| `bor_zadany` | `boron_target` | liczba od 0 do 2500 [ppm]; tylko PWR z borem. Automat boru się wtedy wyłącza, tak jak po ruchu suwakiem |
| `pompa_obiegowa` | `main_pump` | `True` albo `False`; w HTR to dmuchawa helu |
| `pompa_zasilajaca` | `feed_pump` | `True` albo `False` |
| `pompa_chlodzaca` | `cooling_pump` | `True` albo `False` |
| `ekipa` | `crew` | nazwa z przycisku ekipy, na przykład `"Pompa chłodząca"` |

Pompa rusza się razem z całym swoim obiegiem. Można ją też odczytać: `True` znaczy, że jest włączona. Jak szybko się kręci, mówi `obieg`. W BWR pompa obiegowa puszczona przy pełnej nastawie wymiata parę z rdzenia. Moc wtedy skacze i kończy się to SCRAM-em, więc najpierw zmniejsz moc.

Ekipa działa tylko na dyżurze:

- `e.ekipa` mówi, gdzie ekipa teraz jest. Pusty tekst znaczy, że jest wolna.
- Przy dwóch blokach program widzi ekipę tylko u siebie. Gdy jest w drugim bloku, wezwanie przepada i trzeba je powtórzyć. Nazwa zostaje w `e.ekipa` także wtedy, gdy ekipa znalazła usterkę i czeka, aż blok zejdzie z mocy.
- Zajętej ekipy nie da się przekierować. Poza dyżurem nikt nie słucha.
- `e.naprawione` (`e.repaired`) to prawda, gdy usterka jest już naprawiona. Poza dyżurem jest tam `None`.
- W programie z funkcją `krok` nazwy miejsc są po polsku, a w programie z funkcją `step` po angielsku, niezależnie od języka gry.
- Próżna wyprawa kosztuje tyle samo co wysłana przyciskiem.

```python
def krok(e):
    if e.proznia > 8 and e.ekipa == "" and not e.naprawione:
        e.ekipa = "Pompa chłodząca"
```

Wskaźnik, którego nie ma w tym reaktorze, to `None`. Można to sprawdzić: `if e.hel is not None:`. Rachunek z `None` zatrzymuje program i gra pisze wtedy, że ten reaktor może nie mieć takiego wskaźnika. Dzięki temu literówka w nazwie jest błędem od razu, a ten sam program działa w każdym reaktorze. Przyciski z kodem na telefonie podpowiadają tylko wskaźniki, które są.

Ukrytych usterek (`plant.flaw`, `worn`, `seep`, `shift.fault`) program nie widzi. Pilnuje tego test `program_nie_widzi_usterki`.

## Język

Działają: liczby, teksty, `True`, `False`, `None`, zmienne, `global`, `if`, `elif`, `else`, `while`, `for … in range(…)`, `break`, `continue`, `pass`, `def`, `return`, `and`, `or`, `not`, porównania, `+ - * / // % **` oraz `print`, `min`, `max`, `abs`, `round`, `int` i `float`. Nie ma list, klas, modułów, plików ani sieci.

Program, który tu działa, daje w Pythonie 3 to samo. Gra może tylko odmówić: liczby całkowite mają 64 bity, a większe są błędem. Pilnują tego wyniki zapisane z prawdziwego Pythona (`tools/python_wyniki.py`, `tests/python.json`).

Granice jednego wywołania to 10 000 kroków i 100 zagnieżdżonych funkcji. Program ma najwyżej 8192 bajty, a tekst 1000. Z `print` zostaje 50 ostatnich linii. Kroki liczy licznik, a nie zegar, więc program staje na każdym komputerze w tym samym miejscu.

## Gotowe programy

Są trzy: „Za miastem”, „Z poprawką” i „Szuka usterki” (`READY` w `src/pilot.rs`, teksty w `assets/programy/`). Ostatni ma osobny tekst do BWR, PWR, CANDU i HTR, bo w każdym psuje się co innego. Gracz widzi tylko ten do swojego reaktora. Reszta reaktorów dostaje tekst do BWR.

Program podaje miejsce taką nazwą, jaką ma przycisk ekipy. Po czym je poznaje:

| usterka | znak |
|---|---|
| Czujnik poziomu wody | przez godzinę ubyło ponad 10 t wody: wypływa więcej pary, niż wpływa wody |
| Zawór obejścia turbiny | z tego samego ciepła jest o 7% mniej prądu |
| Pompa chłodząca | próżnia na megawat ciepła jest o 25% gorsza |
| Rurki wytwornicy pary | miernik skażonej pary |
| Prysznic stabilizatora | grzałki i prysznic działają naraz |
| Zawór z roztworem boru | boru przybywa, choć pręty są płytko, więc automat go nie dodaje |
| Zbiornik moderatora | ubyło 2% moderatora |
| Rury z helem | ubyło 2% helu |
| Dmuchawa helu | kręci się o 5% wolniej, niż każe moc zadana |

Wzorem jest pierwsza minuta pracy. Program uruchomiony dopiero po początku usterki bierze zepsuty wskaźnik za wzór, więc gorszej próżni, utraty prądu i nadmiaru boru może nie zauważyć.

Gotowy program rozpoznaje się po tekście (`known`). Dlatego gdy zmieniasz taki tekst, dopisz dawny na koniec `more`: projekty graczy mają go w środku. Za sterami i w edytorze i tak pojawi się nowa wersja do tego reaktora (`Ready::fit`), a program gracza zostaje nietknięty.

## Kto jest ważniejszy

1. Reguły automatyki i SCRAM działają przed programem. Gdy reguła właśnie każe pompie stać, program jej nie włączy, i odwrotnie.
2. Gracz: ruch suwakiem mocy wyłącza program. Tak samo działa suwak boru i przełącznik pompy, jeśli program już tym ruszał.
3. Program rusza, gdy model jest rozgrzany. „Od nowa” zaczyna z nowymi zmiennymi.
4. Błąd zatrzymuje program, a elektrownia pracuje dalej na ostatniej nastawie. Krok zakończony błędem niczego nie zmienia.

Czas stoi, gdy gracz pisze: od pierwszej zmiany tekstu do uruchomienia zmian, cofnięcia ich albo zamknięcia strony. Świeci się wtedy „Pauza”, a strona mówi, dlaczego. Potem czas idzie w tym samym tempie co przedtem. Pauza włączona wcześniej przez gracza zostaje. Samo patrzenie na kod i na `print` niczego nie zatrzymuje.

Wynik dyżuru, na którym choć przez chwilę sterował program, nie zapisuje się. Każdy z dwóch bloków ma własny program i żaden nie widzi drugiego: dostaje tylko pomniejszone zapotrzebowanie. Przy magicznym źródle i w lekcjach o czymś innym programów nie ma.

## W kodzie

Program jest w projekcie w polu `program`; projekt bez programu zapisuje się tak jak dawniej. `text` to wersja, która steruje, a `own` to tekst gracza, gdy jest inny: jeszcze nie uruchomiony albo odłożony na czas gotowego programu. Zmienia je tylko `App::set_program`: zmiana samego `own` nie rusza pracującego programu. Cofanie rysunku nie dotyka programu, bo edytor ma własne. Własny program z dyżuru w gotowym BWR leży w `dyzur-program.txt` i wraca, wyłączony, na następnym dyżurze.

`Pilot::new(text).fault` sprawdza tekst bez elektrowni i podaje linię, błąd i radę.

`App::still` znaczy, że czas zatrzymało pisanie, a nie gracz: ustawia je `hold`, a zdejmuje `resume` w każdej klatce.

## Lekcje

Cztery lekcje z rozdziału „Programowanie” są w `src/lesson_code.rs`. Krok może mieć swój początkowy program (`code`) i jeden z dwóch celów:

- **`Write`**: zmień tekst w edytorze.
- **`Fly`**: zmień go i uruchom.

Lekcja nie porównuje tekstu, tylko skutek. Każda nowa wersja jedzie najpierw na sucho (`pilot::rehearse`): po dwadzieścia minut modelu z miastem, które chce 50%, potem 80%, a na koniec 55% przy przeciekającym zaworze. Wynik jest w `Dry`: ile prądu dostało miasto, czy moc się nie waha i co wypisał `print`. Zalicza więc każdy program, który robi to, o co prosi krok.

Lekcje „Jeżeli” i „Program wzywa ekipę” patrzą na drugą próbę (`Eyes`, liczy ją `pilot::show`). Prawie siedem minut sztucznych wskaźników: pompa chłodząca staje, ciśnienie w skraplaczu rośnie do 35 kPa, potem spada tylko wtedy, gdy moc jest mniejsza niż 70%, a na koniec wraca do normy. Potem dwa razy po osiem minut: pompa słabnie albo cieknie obejście, a po wezwaniu ekipy usterka znika. Zapisuje się:

- **`wakes`**: przy jakim ciśnieniu program włącza pompę. Dobrze jest powyżej 12 i najwyżej 30 kPa.
- **`sets`**: moc zadana przy dobrym ciśnieniu, średnio przy złym i gdy znów jest dobre.
- **`calls`**: dokąd i kiedy jedzie ekipa: w zdrowej elektrowni, przy każdej usterce i tuż po naprawie.

Próg wybiera gracz, dlatego w poleceniu stoi „?”. Teksty z polskimi literami, od których zaczynają się kroki, są w `assets/programy/lekcja_*.py`, bez nowej linii na końcu.

Przycisk „Kod z lekcji” wraca do programu, od którego zaczął się krok. Projekt z lekcji ma w nazwie „(lekcja)”, więc zapis nie nadpisuje projektu gracza.

## Edytor

- **Tekst** trzyma `src/desk.rs`: pisanie, zaznaczenie, wcięcia, cofanie i liczba pod suwakiem. Bez rysowania.
- **Na komputerze** kod, kursor i zaznaczenie rysuje `code_box` w `src/app/program.rs`. Gdy `App::writing()` jest prawdą, klawisze trafiają do `Input::strokes`, a skróty gry nie działają. Schowek obsługuje `src/main.rs`.
- **W przeglądarce** pisze się w prawdziwym polu tekstowym nad płótnem, bo tylko ono wysuwa klawiaturę telefonu. W każdej klatce `src/main.rs` woła `window.kod` z `web/index.html`: oddaje stan (`App::sheet`) i dostaje to, co zrobił gracz (`App::hear`). Wcięcia, cofanie i błędy liczy ten sam `desk.rs`.
- **Gotowy program** po pierwszej zmianie staje się „Twoim”. Własny jest jeden, więc gdy już jakiś jest, strona najpierw pyta, czy go zastąpić.
