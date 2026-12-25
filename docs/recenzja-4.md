# Recenzja 4: gdzie w tej grze jest rozgrywka

Stan z 25.12.2026, `main` 5de254b. Kod gry nie był zmieniany.

Znaczki przy zdaniach:

- **[Zmierzone]**: policzone na modelu gry małym programem próbnym, spoza repozytorium.
- **[Z kodu]**: wynika z czytania kodu, bez uruchamiania.
- **[Opinia]**: moja ocena.

## Krótka odpowiedź

1. **Najciekawsze decyzje są w awariach, ale gracz prawie ich nie spotyka.** Ta sama awaria wymaga innego ruchu zależnie od tego, co zbudował. Zlecenia i dyżur z tego nie korzystają.
2. **Projekt prawie nie wpływa na dyżur.** Tani, zwykły i drogi blok dostały po 100 punktów. Budowanie i prowadzenie to dziś dwie osobne gry.
3. **Autor ma rację co do dwóch bloków.** Jest jedna dobra odpowiedź: znajdź chory blok i poczekaj z postojem do późnego wieczora.
4. **Kilku pętli chłodzenia teraz nie robić.** Przy trzech i czterech utrata jednej nic nie kosztuje. Przy dwóch wraca pytanie z dwóch bloków. Przeróbka jest przy tym duża i ryzykowna.
5. **Zamiast tego:** nagła awaria na dyżurze we własnej elektrowni, a obok niej zapasowe pompy. Pierwsze w większości już umie model, drugie jest tanie.

## 1. Gdzie gracz decyduje, a gdzie tylko klika

| Część gry | Jaka to decyzja | Więcej niż jedna dobra odpowiedź? | Czy warto drugi raz? |
|---|---|---|---|
| Budowanie projektu | Jak duże mają być części | Tak, ale gra nie pokazuje różnicy | Mało |
| Zlecenia | Które zabezpieczenie kupić | Dwie, jedna po prostu tańsza | Raz na zlecenie |
| Próby | Żadna, gracz patrzy | Nie dotyczy | Tylko po zmianie projektu |
| Dyżur | Co się zepsuło i kiedy wysłać ekipę | Nie: znajdź i napraw | Kilka razy, potem to samo |
| Dwa bloki | Kiedy zatrzymać chory blok | Nie | Nie |
| Automatyka i program | Jak rozpoznać usterkę z liczb | Tak, wiele sposobów pisania | Tak, dla tych, co lubią programować |
| Awarie | Co zrobić w tej chwili i w tej elektrowni | **Tak, zależy od projektu** | **Tak** |

### Budowanie i zlecenia

Zlecenie na 1350 MW, 72 projekty: sześć kształtów rdzenia, sześć zestawów zabezpieczeń, zwykły i ciasny zbiornik z obudową.

- **[Zmierzone]** 22 projekty przeszły w budżecie. Kosztowały od 2380 do 2935 mln zł przy budżecie 2950.
- **[Zmierzone]** Kształt rdzenia i wielkość zbiornika ani razu nie zmieniły wyniku prób. Liczył się tylko zestaw zabezpieczeń. Przechodził diesel razem z drugim wtryskiem (70 mln) albo ze zbiornikiem z azotem (90 mln).
- **[Z kodu]** Zaoszczędzone pieniądze nic nie dają. Premia zależy tylko od punktów z dyżuru. Kto zmieścił się o 570 mln taniej, ma to samo co ten, kto wydał wszystko.
- **[Zmierzone]** Różnica między projektami jest, tylko jej nie widać. Przy próbie fali, której w tym zleceniu nie ma, projekt z drugim wtryskiem pada po 131 minutach, a z azotem po 331.

Sprawdzony był też „posłuszny gracz”: powiększa to, co wskazuje panel, dokłada to, co radzi podpowiedź, i zmniejsza za duże części.

- **[Zmierzone]** Tak przechodzi zlecenia na 450, 650, 950 i 1350 MW. Na 950 i 1350 wystarczy jedno kliknięcie.
- **[Zmierzone]** Nie przechodzi 150, 1600 i 2000 MW. Na 150 i 1600 zatrzymują go błędy 2 i 3 z listy niżej. Na 2000 nie wystarcza powiększanie rdzenia w górę.

**[Opinia]** Pierwsza budowa każdego reaktora jest ciekawa. W środkowych zleceniach decyzji jest za mało. Brakuje powodu, żeby wybrać tani, drogi albo bezpieczny projekt.

### Próby

**[Z kodu]** Próby lecą same, a gracz czeka na wynik. **[Opinia]** To dobry sprawdzian, ale nie rozgrywka. Wynik „zdane” mógłby mówić też, ile brakowało do stopienia.

### Dyżur

- **[Zmierzone]** Trzy projekty na 1350 MW (2390, 2763 i 3244 mln zł), po sześć losowych dób. Wzorcowy program zdobył 100 punktów w każdej z 18.
- **[Zmierzone]** Żeby trzymać się miasta z dokładnością do 3%, trzeba ruszyć suwakiem 15–18 razy na dobę. Ruch raz na trzy godziny zabiera tylko 3 punkty. To rachunek z samego wykresu miasta.
- **[Z kodu]** Wykres miasta na całą dobę widać od początku, a usterki tylko powoli rosną. Doba przy 60× to 24 minuty.

**[Opinia]** Szukanie usterki z objawów to prawdziwa zagadka, dopóki gracz nie pozna pięciu miejsc. Potem zostaje pilnowanie suwaka.

### Dwa bloki

24 doby: trzy usterki, dwie godziny początku, cztery pory postoju.

| Kiedy chory blok staje | Usterka od 19:00 | Usterka od 20:30 |
|---|---|---|
| Od razu po znalezieniu | 58 | 76 |
| Około 22:40 | 82–84 | 84 |
| Około 00:42 | 90–92 | 92 |

- **[Zmierzone]** Rodzaj usterki prawie nic nie zmienia. Jest jeden wyjątek: zepsuty czujnik od 19:00 i czekanie do 00:42 kończy się wyłączeniem reaktora i zerem punktów.
- **[Zmierzone]** Postój około 22:40 zalicza każdą sprawdzoną dobę.
- **[Z kodu]** Projekt drugiego bloku robi jeden przycisk „Taki sam jak blok 1”. Zagadka na dyżurze jest ta sama co przy jednym bloku.

**[Opinia]** Poprzednia recenzja napisała, że dwa bloki „stawiają prawdziwe pytanie”. Po policzeniu: stawiają je raz.

### Automatyka i program

- **[Zmierzone, wcześniejszy test w repo]** Gotowy program z jedną dopisaną linią daje co najmniej 90 punktów w zwykłej dobie w czterech reaktorach. W trudnej, z dwiema usterkami, nie wystarcza.
- **[Zmierzone]** Ten sam wzorcowy program działa bez zmian w trzech różnych projektach BWR.

**[Opinia]** To jedna z lepszych części gry, bo można pisać na wiele sposobów. Trudna doba jest potrzebna. Na zwykłej nie ma już czego poprawiać.

### Awarie

BWR 1350 MW przez 6 godzin. „Ruch gracza” to otwarcie zaworów i woda z wozów strażackich.

| Co się psuje | Co jest zbudowane | Gracz nic nie robi | Ruch gracza po 2–15 min |
|---|---|---|---|
| Woda zasilająca i główny wtrysk | Nic więcej | Stopiony po 18 min | Nie ratuje, bywa szybciej (10 min) |
| Woda zasilająca i główny wtrysk | Drugi wtrysk | Cały | Cały |
| Woda zasilająca i główny wtrysk | Zbiornik z azotem | Stopiony po 161 min | **Uratowany** |
| Sieć i diesel, jest bateria | Drugi wtrysk | **Cały**, rdzeń odsłonięty po 334 min | Stopiony po 26–35 min |
| Sieć i diesel, jest bateria | Zbiornik z azotem | Cały, rdzeń odsłonięty po 300 min | **Cały, rdzeń stale pod wodą** |

**[Zmierzone]** Przy tej samej awarii ten sam ruch raz ratuje, a raz niszczy rdzeń. Decyduje o tym projekt. Co dzieje się po 6 godzinach, nie było liczone, a rdzeń odsłonięty pod koniec nie jest bezpieczny.

**[Z kodu]** Na dyżurze i w zleceniach tego nie ma. Na dyżurze są tylko powolne usterki, a próby liczą się bez gracza. Zostają lekcje, które mówią, co kliknąć, i swobodna gra.

**[Opinia]** Tu jest najlepsza rozgrywka i jest już w modelu. Trzeba ją tylko włożyć tam, gdzie gracz ma coś do stracenia.

## 2. Czy kilka pętli chłodzenia ma sens

Pętla to pompa i wytwornica pary. Gra ma dziś zawsze jedną.

### Co by z tego wynikało

**[Zmierzone w przybliżeniu]** Przybliżenie: brak pętli to o tyle samo mniejsza pompa i wytwornica. Prawdziwych osobnych pętli nikt jeszcze nie policzył.

| Pracuje | PWR | CANDU |
|---|---|---|
| 3 z 4 pętli | 100% prądu | 100% |
| 2 z 3 pętli | 100% | 91% |
| 1 z 2 pętli | 77% | 57% |

- Przy trzech i czterech pętlach w PWR gracz odcina zepsutą i nic nie traci. Nie ma o czym decydować.
- Przy dwóch pyta, kiedy odciąć chorą połowę. To samo pytanie co w dwóch blokach.
- **[Opinia]** Ciekawie byłoby dopiero przy pękniętej rurce, gdy trzeba zgadnąć, która wytwornica cieknie. To dobra lekcja, ale mało na tak dużą przeróbkę.

### Ile by to kosztowało

**[Z kodu]** Miejsca do zmiany (numery linii w 5de254b):

| Plik | Co zakłada jedną pętlę |
|---|---|
| `src/plan.rs` | `first()` bierze pierwszą część danego rodzaju (676). Wielkość wytwornicy (1034–1045), suma pomp (1133–1135), uwaga „Druga wytwornica pary nic tu nie daje” (1252), spis pomp (1275–1303), prognoza prądu (577–601), gotowce (1571–1600) |
| `src/plant.rs` | `Circuit` (174–195) i `Primary` (761) to jedna pętla. Wytwornica to jeden zbiornik z jednym poziomem i ciśnieniem. Do tego obieg (1180–1305), ustalona praca (1112), regulatory (2046 i dalej), przepływy (2670 i dalej), jedna pęknięta rurka |
| `src/scene.rs`, `src/flow.rs`, `src/run.rs` | Rysunek pętli i wytwornicy (`scene.rs` 1099–1150), woda i para w rurach (`flow.rs` 138, 194–200, 278), ruch wody (`run.rs` 442–445) |
| `src/real.rs` | Nic takiego nie znalazłem |
| Reszta | Napisy i odczyty w `app.rs`, `app/rules.rs`, czujniki w `auto.rs`, dane dla programu w `pilot.rs`, `remedy.rs`, `dose.rs`, miejsca usterek w `shift.rs`, dziury w `trial.rs`, ceny w `order.rs` |

- **Zapis projektu:** format wystarczy, bo mieści dowolną liczbę części i rur. Stary projekt z drugą wytwornicą narysowaną na niby zacząłby jednak działać inaczej.
- **Lekcje i testy:** pętli dotyka około dziesięciu plików z lekcjami. W samym `tests/samouczek.rs` jest 59 odwołań do obiegu pierwotnego. Dla jednej pętli wyniki musiałyby zostać co do bitu takie same, inaczej posypią się lekcje i wzorcowe wyniki programów.
- **[Opinia]** Duża praca, większa niż dwa bloki, z największym ryzykiem w całej kolejce.

### Co gra już umie: kilka pomp w jednej rurze

Każda pompa ma własny wyłącznik. **[Zmierzone]** Jedna staje przy pełnej mocy:

| Pompy | Co się dzieje |
|---|---|
| Obiegowe PWR, 2 | Wyłączenie reaktora po 22 s, zmniejszenie mocy nie pomaga |
| Obiegowe PWR, 3 lub 4 | Prawie bez straty |
| Zasilające BWR, 2 | Wyłączenie po 98 s. **Gdy gracz zmniejszy moc: 692 MW zostaje** |
| Zasilające BWR, 3 | Wyłączenie po 4 min. **Gdy zmniejszy: 918 MW** |
| Zasilające BWR, 4 | Wyłączenie po 19 min. **Gdy zmniejszy: 1037 MW** |
| Zasilające PWR, 3 | Wyłączenie po ok. 6 min. **Gdy zmniejszy: 635 MW** |
| Chłodzące BWR, 2 / 3 / 4 | 1234 / 1300 / 1327 z 1386 MW, bez wyłączenia |

Tu są obie decyzje naraz: przy budowie, na ile pomp podzielić przepływ, i na dyżurze, czy zdążyć zmniejszyć moc.

**[Z kodu]** Cena pompy zależy tylko od wydajności. Cztery małe kosztują tyle co jedna duża, więc dziś podział nic nie kosztuje. Trzeba dodać stałą opłatę za każdą sztukę.

### Porównanie kierunków

| Kierunek | Co wnosi | Wielkość | Ryzyko | Ocena [Opinia] |
|---|---|---|---|---|
| **Nagła awaria na dyżurze** | Projekt decyduje, co trzeba zrobić | Średnia | Małe, fizyka jest | **Najlepszy** |
| **Zapasowe pompy** | Zapas kosztuje, ale ratuje dobę | Mała do średniej | Małe | **Drugi** |
| **Pieniądze coś znaczą** | Tani czy bezpieczny | Mała | Bardzo małe | Trzeci, wzmacnia oba |
| Kilka pętli | Która wytwornica cieknie | Duża | Duże | Nie teraz |
| Więcej bloków | Nic nowego | Duża | Średnie | Nie |

Zapasowe pompy to najmniejsza wersja pomysłu „jeden wielki reaktor, w którym sama wielkość stwarza kłopoty”. Jeśli chwycą, pętle można rozważyć jeszcze raz.

### Najmniejsza wersja oczami gracza

**Budowa.** Rura zasilająca wymaga 100% przepływu. Gracz wybiera:

- jedną pompę 100%: najtaniej, ale jej awaria zatrzymuje blok,
- dwie po 50%: trochę drożej, po awarii trzeba szybko zmniejszyć moc,
- trzy po 50%: najdrożej, po awarii włącza zapasową i miasto nic nie zauważy.

Panel mówi przy tym jednym zdaniem: „Gdy stanie jedna pompa: 692 MW, jeśli zdążysz zmniejszyć moc”.

**Dyżur.**

1. O 20:10 staje pompa nr 2. Gra sama zwalnia do 1×, rysunek ją zaznacza, a pasek mówi: „Pompa zasilająca nr 2 stanęła”.
2. Gracz włącza zapasową, zmniejsza moc albo ryzykuje.
3. Ekipa naprawia pompę przy pracującym bloku. Przez ten czas nie ma zapasu, a wieczorny szczyt trwa.

**Co może pójść źle:** gracz zmniejszy moc za późno i reaktor się wyłączy; wyśle ekipę do pompy, gdy psuje się co innego; druga pompa stanie w czasie naprawy.

**Awaria.** Na niektórych dyżurach zamiast pompy ginie sieć, pęka rura albo milknie wtrysk. Gra też zwalnia, ale nie mówi, co kliknąć. Gracz patrzy, co zbudował, i wybiera.

**Uwaga:** przy 60× te 98 sekund to mniej niż 2 sekundy przed ekranem. **[Z kodu]** Dziś gra zwalnia sama tylko po wybuchu, pęknięciu i otwarciu zaworu bezpieczeństwa albo z tempa większego niż 60×. Bez zwalniania przy zatrzymaniu pompy ta decyzja nie istnieje.

## 3. Kolejka

1. **Błędy, które psują wybór przy budowie** (mała, zrobione na `bledy-projektu`: wyłączona zapasowa pompa niczego nie psuje, a zużyta szkodzi jak dawniej, prognoza HTR patrzy na 12 godzin, a panel wskazuje element, którego powiększenie da najwięcej prądu. Zostało: przy rdzeniu HTR od 360 w górę i za słabej dmuchawie albo wytwornicy prognoza bywa o kilka, a skrajnie o kilkadziesiąt procent inna niż model, bo ksenon się kołysze).
   - Co: trzy błędy z listy niżej. Przy okazji dwa bloki poza główną ścieżkę.
   - Po co: zapasowa pompa ma pomagać, a panel wskazywać prawdziwego winnego.
   - Pliki: `plan.rs` (`check`, `foresee`), `plant.rs` (`share`, `control`), `order.rs`, `app/orders.rs`.
   - Udało się, gdy: blok z dwiema pompami po 100% i jedną wyłączoną daje tyle, ile blok z jedną; posłuszny gracz dochodzi do 1600 MW; prognoza HTR zgadza się z modelem co do 1,5% także dla wysokiego rdzenia; stare gotowce dają te same liczby.
2. **Nagła awaria na dyżurze** (średnia, zrobione na `nagla-awaria`: co drugi dyżur od 950 MW, `Mishap` i `Crisis` w `shift.rs`; dobrze wysłana ekipa daje co najmniej 75 punktów w każdym projekcie, a zawory i wozy ratują tylko BWR z azotem. Dyżur kończy się po 4 godzinach od awarii, a zamiast powrotu prądu liczy się naprawa).
   - Co: w zleceniach od 950 MW w górę dyżur może przynieść jedną prawdziwą awarię. Na początek trzy w BWR i PWR: brak sieci i diesla, pęknięta rura, brak wody zasilającej i wtrysku. Gra zwalnia do 1×. Punkty za cały rdzeń, za brak skażenia i za powrót prądu. Po dyżurze krótko: co cię uratowało i co by pomogło.
   - Po co: to, co gracz zbudował, wreszcie decyduje o tym, co robi.
   - Pliki: `shift.rs`, `app/duty.rs`, `app/orders.rs`, `app.rs` (tempo), `order.rs`, `tests/dyzur.rs`.
   - Udało się, gdy: dwa projekty, które przeszły odbiór, wymagają w tej samej awarii innego ruchu; żaden stały zestaw kliknięć nie zalicza wszystkich; każda awaria da się przeżyć w każdym projekcie po odbiorze.
3. **Zapasowe pompy** (mała do średniej, zrobione na `zapasowe-pompy`: `Stall` w `shift.rs`, `Pump::dead` w `plant.rs`, `Check::without` w `plan.rs`, 15 mln zł za każdą następną pompę w obiegu. Ta sama awaria daje około 70 punktów przy jednej pompie i 100 przy trzech po 50%. Dwie po 50% dają w chłodzeniu 100, a w zasilaniu BWR 70 bez ruchu gracza i 98, gdy zmniejszy moc po 20 sekundach. W PWR szybkie zmniejszenie mocy przy pełnym obciążeniu nie pomaga. Po postoju dyżur kończy się po godzinie, bo po utracie jedynej pompy ponowny rozruch PWR i CANDU w pomiarze często się nie udawał. Program takich awarii nie dostaje).
   - Co: usterka jednej pompy zamiast całego obiegu, włączenie zapasu, naprawa w czasie pracy, stała opłata za sztukę, zdanie w panelu o utracie jednej pompy.
   - Po co: pierwsza decyzja o zapasie, która wraca na dyżurze.
   - Pliki: `plant.rs` (`Pump`, `share`, `control`), `shift.rs` (miejsce z numerem), `plan.rs`, `order.rs` (`worth`), `app.rs`, `app/duty.rs`, `pilot.rs`.
   - Udało się, gdy: w tej samej dobie układy 1×100, 2×50 i 3×50 dają różne wyniki, a najdroższy nie zawsze się opłaca.
4. **Pieniądze coś znaczą** (mała, zrobione na `pieniadze`: 30% różnicy między budżetem bez premii a najniższą ceną zaliczonego projektu, najwyżej 150 mln zł, druga linia w `zlecenia.txt`. Próby mówią, jak długo rdzeń wystawał z wody i jak blisko granicy było ciśnienie w obudowie. Nie mówią, ile godzin brakło do odsłonięcia rdzenia, bo trzeba by liczyć każdą próbę dłużej).
   - Co: część oszczędności przechodzi do następnego budżetu, a karta zlecenia pamięta osobno najlepszy wynik i najniższą cenę. Próby pokazują zapas, na przykład „do odsłonięcia rdzenia brakło 3 godzin”.
   - Po co: jest powód, by zagrać zlecenie drugi raz i świadomie ryzykować.
   - Pliki: `order.rs` (zapis i budżet), `app/orders.rs`, `trial.rs`, `app/trials.rs`.
   - Udało się, gdy: tani i bezpieczny projekt dostają różne nagrody i żaden nie wygrywa we wszystkim; stary zapis postępu się wczytuje.
5. **Miasto nie całkiem do przewidzenia** (mała do średniej, zrobione na `miasto`: `Shift::moody` i `Shift::doubled`. Suwak ustawiany raz na trzy godziny według wykresu daje w BWR 1350 88–92 punkty zamiast 98, a pilnowany co minutę 100. Gotowy program z jedną dopisaną linią nie zaliczył żadnej z 12 dób w zleceniach na 950 i 1350 MW. Pierwsze zlecenie, Aglomeracja, zwykły dyżur i „Doba na próbę” są bez zmian).
   - Co: wykres jest prognozą, a prawdziwe miasto czasem się od niej różni. W większych zleceniach bywają dwie usterki, tak jak w trudnej dobie dla programu.
   - Po co: suwak przestaje być przepisywaniem wykresu, a program ma czego pilnować.
   - Pliki: `shift.rs`, `app/duty.rs`, `contest.rs`, `docs/program.md`, `tests/dyzur.rs`, `tests/program.rs`.
   - Udało się, gdy: suwak ustawiany raz na trzy godziny według wykresu traci wyraźnie więcej niż dzisiejsze 3 punkty, a gotowy program z jedną linią nie zalicza dużych zleceń.
6. **Dwie lekcje do nowych rzeczy** (średnia, po 2 i 3).
   - Co: „Zapasowa pompa” oraz „Ta sama awaria, dwie elektrownie”, gdzie ten sam ruch raz pomaga, a raz szkodzi.
   - Po co: gracz uczy się pytać „co ja tu mam?”, a nie zapamiętywać kolejności kliknięć.
   - Pliki: nowy `lesson_spares.rs`, `lesson_rescue.rs`, `lesson.rs`, `tests/samouczek.rs`.
   - Udało się, gdy: obie lekcje przechodzą w teście, a zły ruch w drugiej naprawdę kończy się gorzej na modelu.

Zadania 1 i 4 oba ruszają `order.rs` i `app/orders.rs`, a 2, 3 i 5 `shift.rs`, więc najlepiej robić je po kolei.

### Co zrobić z dwoma blokami

**Schować jednym małym ruchem.** Aglomeracja zostaje na końcu listy jako „Zadanie dodatkowe” i nie liczy się do „To było ostatnie”. Lekcja o blokach też jest dodatkowa. Kod, zapisy i zdobyte wyniki zostają.

- **Dlaczego nie usuwać:** to już działa i ma testy. Usuwanie dałoby ryzyko w zapisach, a graczowi nic.
- **Dlaczego nie poprawiać:** ciekawsze stałyby się dopiero dwa różne bloki z nagłą awarią. Najpierw niech ta awaria sprawdzi się w jednym.
- **Gdzie:** `Book::count` w `order.rs`, komunikat i lista kart w `app/orders.rs`, lista w `lesson.rs`.

## Błędy

Wszystkie trzy zmierzone na modelu.

1. **Zapasowa pompa chłodząca psuje elektrownię.**
   - Kroki: gotowy BWR, wstaw drugą pompę 100% w zimną rurę (+40 mln zł), Uruchom, wyłącz jedną z dwóch.
   - Wynik po godzinie: 1227 MW. Bez zapasowej pompy ten sam blok daje 1385 MW. W PWR 881 zamiast 962 MW.
   - Przyczyna [Z kodu]: obieg liczy się na sumę wszystkich pomp (`plan.rs`, `check`), a `Plant::share` (`plant.rs`, ok. 1955) dzieli przez tę sumę. Usterka chłodzenia na dyżurze (`worn`) osłabia cały obieg, więc zapas też nie pomaga.
2. **Prognoza HTR obiecuje prąd, którego nie będzie.**
   - Kroki: zlecenie na 150 MW, rdzeń 80×360, wytwornica szeroka na 130, turbina na 300, dmuchawa 110%, pompa zasilająca 150%, skraplacz 240×260, chłodnia 300.
   - Wynik: panel obiecuje 157 MW. Model dochodzi do 155 MW, a po 1 godz. 46 min reaktor wyłącza się przez za wysokie ciśnienie. Próba pełnej mocy nie przechodzi. Panel ostrzega o słabej dmuchawie i wytwornicy, ale prognozy nie obniża.
3. **W dużym PWR panel wskazuje złego winnego.**
   - Kroki: zlecenie na 1600 MW, podnoś rdzeń, aż wystarczy ciepła (90×140), potem powiększaj tylko to, co wskazuje „Przewidywany prąd”.
   - Wynik: 0 MW i „skraplacz” jako winny, nawet gdy ma absurdalną wielkość. Pomaga dopiero mocniejsza pompa obiegowa albo większa wytwornica. Wystarczy jedno z nich, żeby było 1716 MW.
   - Przyczyna [Z kodu, zgodna z pomiarem]: `foresee` sprawdza braki po jednym. Za słaba pompa i za mała wytwornica osobno wystarczają, a razem dają zero, więc żadna nie wychodzi na winną. Prawdę mówią tylko uwagi w Sprawdzeniu.

## Czego nie sprawdzono

- Prawdziwego gracza. „Ciekawe” i „nudne” to wnioski z liczb i kodu.
- Przeglądarki, telefonu i wersji angielskiej.
- Pełnego zestawu testów i całego przejścia lekcji.
- 72 projektów w innych zleceniach niż 1350 MW. Tam grał tylko „posłuszny gracz”.
- Prawdziwych osobnych pętli. Liczby o nich to przybliżenie.
- Awarii poza BWR 1350 MW, dłuższych niż 6 godzin i z ruchem gracza późniejszym niż po 15 minutach. Przed zadaniem 2 trzeba tak samo policzyć PWR.
- Dyżuru w HTR, PWR i CANDU przy różnych projektach.
