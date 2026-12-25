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

Wynik dyżuru, na którym choć przez chwilę sterował program, nie zapisuje się. W lekcjach i przy magicznym źródle programów nie ma.

## W kodzie

Program jest w projekcie w polu `program` (`on`, `text`); projekt bez programu zapisuje się tak jak dawniej. Zmienia go tylko `App::set_program`. `Pilot::new(text).fault` sprawdza tekst bez elektrowni i podaje linię, błąd i radę. Kod rysuje `code_box` w `src/app/program.rs`.
