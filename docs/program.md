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
| `moc_zadana` | `target` | nastawa mocy, od 0.05 do 1; tylko to można ustawić |
| `moc` | `power` | prąd [MW]; na okręcie moc śruby, w basenie ciepło |
| `zapotrzebowanie` | `demand` | ile chce miasto [MW]; poza dyżurem tyle, ile `pelna_moc` |
| `pelna_moc` | `full_power` | `moc` tej elektrowni przy nastawie 1 [MW] |
| `moc_reaktora` | `reactor_power` | ciepło z rdzenia [MW] |
| `czas` | `time` | sekundy od początku |
| `poziom` | `level` | poziom wody [m] |
| `cisnienie` | `pressure` | ciśnienie w reaktorze [bar] |
| `proznia` | `vacuum` | ciśnienie w skraplaczu [kPa] |
| `temperatura_paliwa` | `fuel_temperature` | najgorętsze paliwo [°C] |
| `prety` | `rods` | jak głęboko są pręty, od 0 do 1 |
| `para`, `woda` | `steam`, `feedwater` | przepływ pary i wody zasilającej [kg/s] |
| `obejscie` | `bypass` | otwarcie obejścia turbiny, od 0 do 1 |
| `siec`, `scram` | `grid`, `scram` | prawda albo fałsz |

## Język

Działają: liczby, teksty, `True`, `False`, `None`, zmienne, `global`, `if`, `elif`, `else`, `while`, `for … in range(…)`, `break`, `continue`, `pass`, `def`, `return`, `and`, `or`, `not`, porównania, `+ - * / // % **` oraz `print`, `min`, `max`, `abs`, `round`, `int` i `float`. Nie ma list, klas, modułów, plików ani sieci.

Program, który tu działa, daje w Pythonie 3 to samo. Gra może tylko odmówić: liczby całkowite mają 64 bity, a większe są błędem. Pilnują tego wyniki zapisane z prawdziwego Pythona (`tools/python_wyniki.py`, `tests/python.json`).

Granice jednego wywołania to 10 000 kroków i 100 zagnieżdżonych funkcji. Program ma najwyżej 8192 bajty, a tekst 1000. Z `print` zostaje 50 ostatnich linii. Kroki liczy licznik, a nie zegar, więc program staje na każdym komputerze w tym samym miejscu.

## Kto jest ważniejszy

1. Reguły automatyki i SCRAM działają przed programem. Program ustawia tylko moc zadaną, tak jak suwak.
2. Gracz: ruch suwakiem mocy wyłącza program.
3. Program rusza, gdy model jest rozgrzany. „Od nowa” zaczyna z nowymi zmiennymi.
4. Błąd zatrzymuje program, a elektrownia pracuje dalej na ostatniej nastawie. Krok zakończony błędem niczego nie zmienia.

Wynik dyżuru, na którym choć przez chwilę sterował program, nie zapisuje się. Przy magicznym źródle i w lekcjach o czymś innym programów nie ma.

## W kodzie

Program jest w projekcie w polu `program`; projekt bez programu zapisuje się tak jak dawniej. `text` to wersja, która steruje, a `own` to tekst gracza, gdy jest inny: jeszcze nie uruchomiony albo odłożony na czas gotowego programu. Zmienia je tylko `App::set_program`: zmiana samego `own` nie rusza pracującego programu. Cofanie rysunku nie dotyka programu, bo edytor ma własne. Własny program z dyżuru w gotowym BWR leży w `dyzur-program.txt` i wraca, wyłączony, na następnym dyżurze.

`Pilot::new(text).fault` sprawdza tekst bez elektrowni i podaje linię, błąd i radę.

## Lekcje

Dwie lekcje z rozdziału „Programowanie” są w `src/lesson_code.rs`. Krok może mieć swój początkowy program (`code`) i jeden z dwóch celów:

- **`Write`**: zmień tekst w edytorze.
- **`Fly`**: zmień go i uruchom.

Lekcja nie porównuje tekstu, tylko skutek. Każda nowa wersja jedzie najpierw na sucho (`pilot::rehearse`): po dwadzieścia minut modelu z miastem, które chce 50%, potem 80%, a na koniec 55% przy przeciekającym zaworze. Wynik jest w `Dry`: ile prądu dostało miasto, czy moc się nie waha i co wypisał `print`. Zalicza więc każdy program, który robi to, o co prosi krok.

Przycisk „Kod z lekcji” wraca do programu, od którego zaczął się krok. Projekt z lekcji ma w nazwie „(lekcja)”, więc zapis nie nadpisuje projektu gracza.

## Edytor

- **Tekst** trzyma `src/desk.rs`: pisanie, zaznaczenie, wcięcia, cofanie i liczba pod suwakiem. Bez rysowania.
- **Na komputerze** kod, kursor i zaznaczenie rysuje `code_box` w `src/app/program.rs`. Gdy `App::writing()` jest prawdą, klawisze trafiają do `Input::strokes`, a skróty gry nie działają. Schowek obsługuje `src/main.rs`.
- **W przeglądarce** pisze się w prawdziwym polu tekstowym nad płótnem, bo tylko ono wysuwa klawiaturę telefonu. W każdej klatce `src/main.rs` woła `window.kod` z `web/index.html`: oddaje stan (`App::sheet`) i dostaje to, co zrobił gracz (`App::hear`). Wcięcia, cofanie i błędy liczy ten sam `desk.rs`.
- **Gotowy program** po pierwszej zmianie staje się „Twoim”. Własny jest jeden, więc gdy już jakiś jest, strona najpierw pyta, czy go zastąpić.
