# Co mają prawdziwe elektrownie, a czego gra nie ma

Stan gry: 30.12.2026, commit e39e6d4 (wersja 0.3.0). Powstał tylko ten dokument, kod jest bez zmian.

**Jak czytać oznaczenia**

- Przy faktach: bez znaku = dokument lub strona przeczytane; **[W]** = z wyników wyszukiwania albo z Wikipedii, bez czytania źródła; **[?]** = niepotwierdzone; **[ocena]** = moje zdanie.
- Koszt: **mały** = kilka miejsc w kodzie; **średni** = nowa część w edytorze albo nowe zachowanie modelu, razem z rysunkiem; **duży** = nowy podsystem. Kosztów nie sprawdzałem próbą w kodzie.
- `plik.rs:123` to numer wiersza w `src/`.

## 1. Dziesięć najlepszych braków

Punkty 1–4 i 6–8 są już w grze (30.12.2026), opis w `docs/model.md`.

Kolejność: wartość dla gracza do kosztu [ocena]. Nic z tej listy nie wymaga nowej lekcji, wystarczy dyżur, próba albo zlecenie.

| Nr | Brak | Co gracz robi | Co widzi | Koszt |
|---|---|---|---|---|
| 1 | Upał | zmniejsza moc albo wcześniej buduje większą chłodnię | rozgrzane powietrze, gorsza próżnia, spadające megawaty | mały |
| 2 | Moc BWR regulowana przepływem wody | na dyżurze kręci pompami obiegowymi zamiast prętami | pary w rdzeniu mniej lub więcej, a moc idzie za nią w minutę | mały lub średni |
| 3 | Rozbieg turbiny po utracie obciążenia | wybiera zawory szybkie i sprawdza je, zanim będą potrzebne | licznik obrotów rośnie ponad 100%, a bez zaworów turbina się rozrywa | mały lub średni |
| 4 | Praca na własne potrzeby | gdy sieć znika, utrzymuje blok na małej mocy, zamiast go gasić | miasto ciemne, a elektrownia świeci i sama potem je budzi | średni |
| 5 | Próby diesli i pomp | przed dyżurem sprawdza urządzenie albo ryzykuje | dymiący diesel na próbie albo cisza, gdy zgaśnie prąd | mały |
| 6 | Zraszanie obudowy i łączenie wodoru z tlenem | wybiera, na co wydać miejsce i pieniądze: natrysk, płytki czy filtr | deszcz pod kopułą, para znika, ciśnienie spada | średni |
| 7 | Chwytacz stopionego rdzenia | stawia misę pod zbiornikiem albo ryzykuje beton | lawa rozlewa się w misie i gaśnie pod wodą | średni |
| 8 | Zbiornik wody nad reaktorem | wybiera chłodzenie, które działa bez prądu i bez ludzi | woda spływa z góry po obudowie, para bije z dachu | średni |
| 9 | Kampania i remont | decyduje, kiedy stanąć na wymianę paliwa i co przy okazji naprawić | otwarty reaktor, ludzie, rusztowania, zegar postoju | średni |
| 10 | Pożar i rezerwowa nastawnia | opuszcza dymiącą sterownię i steruje z drugiego pokoju | dym, bieg korytarzem, mały pulpit z tymi samymi ekranami | duży |

### Dlaczego te i gdzie w kodzie

**1. Upał.** Latem rzeka i powietrze są cieplejsze, więc skraplacz działa gorzej, a przepisy nie pozwalają zbytnio grzać rzeki. Golfech we Francji ma granicę 28 °C w Garonnie; w czerwcu 2026 z powodu upałów ubyło tam ok. 4 GW [W] ([oEnergetice][oene], [Euronews][euro]). Gra ma na stałe powietrze 18 °C (`plant.rs:1264`, `plant.rs:3144`) i morze 10 °C (`plant.rs:672`), więc pogoda niczego nie zmienia. Wystarczy zmienna temperatura na dyżurze (`shift.rs:811`, obok dobowego zapotrzebowania). Drugi krok: dać lądowym projektom czerpnię morską i meduzy, patrz rozdział 5.4.

**2. Przepływ zamiast prętów w BWR.** Szybsza woda wypłukuje parę z rdzenia, neutrony lepiej zwalniają i moc rośnie. Według symulatora IAEA do 65% mocy prowadzą pręty, a wyżej głównie przepływ, z szybkością 30% na minutę (`docs/iaea-przeglad.md`, w. 58). Gra już liczy przepływ `recirc` i jego skutek dla mocy, ale pompy są tylko włączone albo wyłączone (`plant.rs:2372`), a `docs/model.md` sam wymienia ten brak. Zysk: BWR na dyżurze dostaje własny sposób prowadzenia, inny niż w PWR. Mały wykres „moc i przepływ” z zakazanym rogiem to dodatek na później.

**3. Rozbieg turbiny.** Gdy generator nagle traci odbiorców, para rozpędza wał. Prawdziwa turbina ma do tego osobne szybkie zawory przed częścią wysokoprężną i przed niskoprężnymi ([NRC 7.3][n73]). W Salem-2 w 1991 r. trzy zawory zabezpieczenia nie zadziałały i turbina się rozpadła [W] ([NRC][salem]). W grze obroty są przycięte do 100% (`plant.rs:2314`). Zniszczenie turbiny z pożarem wodoru już istnieje (`wet.rs:11`, `wet.rs:105`), brakuje tylko tej przyczyny. Pomysł był już w `docs/elektrownia.md` (ranking, nr 7).

**4. Praca na własne potrzeby.** Blok odcięty od sieci może zejść z mocy i zasilać tylko swoje pompy. Francuskie bloki potrafią tak pracować do 24 godzin, a nadzór uważa to za warunek szybkiego odbudowania sieci ([ASNR 2026][asnr]). Próba w Civaux w 2023 r. się nie udała: czujniki się nie zgadzały, zawory pary zostały zamknięte, obroty spadły i reaktor się wyłączył ([ASNR 2026][asnr]). W Hiszpanii 28.04.2025 pracujące bloki wyłączyły się same, a prąd z zewnątrz wrócił po 5-15 godzinach ([CSN][csn]). W grze zanik sieci zawsze odcina turbinę i wyłącza reaktor (`backup.rs:211`). Potrzebne: obejście turbiny o dużej wydajności (EPR: 60% pary, [EDF 10][edf10]), obroty z punktu 3 i powrót do sieci przyciskiem, który już jest (`plant.rs:2089`).

**5. Próby diesli i pomp.** Urządzenie awaryjne stoi miesiącami, więc jego usterki nie widać. Prawdziwe diesle uruchamia się co miesiąc, a co jakiś czas pracują całą dobę pod obciążeniem [W] ([NRC][edg1], [NRC][edg2]). W Trillo podczas hiszpańskiej awarii jeden diesel nie ruszył i zastąpił go inny ([CSN][csn]). W Vogtle w 1990 r. ciężarówka przewróciła słup na transformator, jeden diesel był rozebrany do przeglądu, a drugi nie ruszył od razu: blok był bez prądu 36 minut ([NRC 6.0][n60]). W grze zepsuty diesel to los (`shift.rs:118`). Dodać przed dyżurem przycisk „Sprawdź diesla”: kosztuje czas i na chwilę zabiera rezerwę, ale ujawnia ukrytą usterkę. Uwaga: gracz nie może mieć jednego dobrego wyboru na zawsze, więc czasu ma starczyć na jedną lub dwie próby.

**6. Zraszanie i rekombinatory.** Zimny deszcz skrapla parę w obudowie, a dodatek wodorotlenku sodu wiąże promieniotwórczy jod. Rekombinator łączy wodór z tlenem w wodę, zanim się uzbiera; starszy, elektryczny robi to przy ok. 613 °C ([NRC 5.4][n54]), nowszy działa sam, na płytkach z katalizatorem, bez prądu [W] ([Wikipedia][par]). W grze jest tylko filtr upustu (`backup.rs:7`, `plant.rs:3187`). Ciśnienie i wodór są już liczone w jednym miejscu (`plant.rs:3174-3187`). Zraszanie potrzebuje prądu, rekombinator jest powolny, filtr wypuszcza gaz: każde ma inną wadę, więc wybór jest prawdziwy.

**7. Chwytacz rdzenia.** Misa pod zbiornikiem, w której stopione paliwo się rozlewa i stygnie, zamiast wgryzać się w fundament. Ma go EPR (rozlew ok. 170 m² [W], [Wikipedia][catch]) i rosyjskie WWER-1200; ten w Leningradzie waży 157 t ([WNN][wnncc]). W grze stop już wypływa i wgryza się w beton (`plant.rs:2937`, `scene.rs:1949`), więc nowa część zmienia tylko koniec tej drogi. Daje cel próbie „najgorszy przypadek” (`trial.rs:19`), w której dziś można tylko ograniczać straty [ocena].

**8. Woda nad reaktorem.** W AP1000 po utracie prądu ciepło odbierają zbiorniki leżące wyżej niż rdzeń: woda płynie sama, a człowiek nie musi nic robić przez 72 godziny ([Westinghouse][wblack]). Gra ma tylko mały zbiornik pod azotem (240 t, `backup.rs:120`) i pompę napędzaną parą. Nowa część „Zbiornik na dachu” byłaby droga i zajmowała miejsce, ale wygrywała z długim brakiem prądu. Trudność: musi kiedyś się skończyć, inaczej unieważni resztę zabezpieczeń.

**9. Kampania i remont.** Prawdziwy reaktor lekkowodny staje co 18-24 miesiące, wymienia ok. 1/3 paliwa i zwykle robi to wiosną lub jesienią, gdy prądu trzeba najmniej. W USA trwało to średnio 34 dni w 2024 r. [W] ([EIA][eia]). Dzień postoju kosztuje rzędu miliona dolarów [W] ([Power Engineering][outage], [ANS][ansout]). Gra ma wymianę paliwa, skok o miesiąc (`fuel.rs:225`) i zapas w dobach (`fuel.rs:82`), ale postój nic nie kosztuje. Wystarczy rok z 12 miesięcy na jednej osi: gracz ustawia dwa klocki (paliwo i naprawy), a miasto ma zimą większy apetyt.

**10. Pożar i rezerwowa nastawnia.** Flamanville 3 ma drugi pokój z takimi samymi ekranami na wypadek pożaru sterowni ([EDF 17][edf17]). W Browns Ferry w 1975 r. świeca robotnika podpaliła uszczelnienie kabli i zniszczyła przewody do zabezpieczeń [W] ([NRC][bf], [NEI][bfnei]). W próbach dym zasłaniał całą salę wielkości nastawni po 6-15 minutach [W] ([NRC][cr4527]). To najlepszy powód, by po elektrowni chodzić, a nie tylko ją oglądać. Zależy od spaceru i sterowni 3D, więc na końcu.

**Blisko listy:** czerpnia morska z sitami i meduzami, pożar transformatora, gadolin w CANDU, kilka czujników zamiast jednego, moc netto w zleceniach. Są w rozdziałach 4-6.

## 2. Co ma być widać w spacerze 3D

Liczby pochodzą z różnych bloków (EPR ok. 1650-1750 MW, Westinghouse ok. 1150 MW), więc służą do proporcji, a nie do kopiowania.

### Hala turbin

| Rzecz | Wymiar | Źródło |
|---|---|---|
| Hala, EPR Flamanville | 120 m dł., 60 m szer. i wys. | [Baudin][scia] |
| Hala, Olkiluoto 3 | 100 m dł., 60 m szer. i wys. | [Power Technology][ol3] |
| Poziom, na którym leży wał | 16,6 m nad ziemią | [Baudin][scia] |
| Wał z generatorem | 60-70 m | [W] [WNN][sizec] |
| Generator, sam stojan | 12 m, 450 t | [W] [WNN][stator] |
| Ostatnia łopatka | 1,75-1,9 m; wirnik ok. 7 m średnicy | [W] [GE][ge] |
| Osuszacz-przegrzewacz, leżący walec | śr. 4,3-5,8 m, dł. 16-19 m, 260-440 t | [W] [Arabelle][msr] |
| Suwnica nad całą halą | rozpiętość 51 m, udźwig 300 t | [Baudin][scia] |
| Zbiornik oleju łożyskowego | ok. 57 m³ | [NRC 7.3][n73] |
| Skraplacz | pod turbiną, a nie obok; wymiary [?] | [NRC 7.2][n72] |
| Odgazowywacz, duży zbiornik wody zasilającej | jest; miejsce i wymiary [?] | [EDF 10][edf10] |

- Dla klimatu: panel wodoru generatora, obracarka, która na postoju kręci wałem ok. 1,5 obr/min ([NRC 7.3][n73]), grube osłonięte szyny do transformatora.
- W BWR para niesie azot-16, który zanika w połowie po ok. 7 s. W czasie pracy ludzie nie wchodzą do hali turbin [W] ([Wikipedia][n16]). Dobry powód na zamknięte drzwi i trzaski licznika.
- Stare RBMK: jedna hala ok. 600 m dla kilku bloków [W] ([hwinfo][rbmkbook]). Tricastin: cztery bloki, ok. 400 m [W] ([EDF][tric]).

### Hala reaktora

| Rzecz | Wymiar | Źródło |
|---|---|---|
| Obudowa PWR, wnętrze | śr. 37,8 m, wys. 61,9 m | [NRC 5.3][n53] |
| Jej ściana i kopuła | 1,07 m i 0,76 m betonu, w środku blacha ok. 6 mm | [NRC 5.3][n53] |
| Budynek reaktora EPR | śr. 57 m, wys. ok. 70 m z podziemiem | [Power Technology][ol3] |
| Śluza dla ludzi / właz na sprzęt | śr. ok. 3 m / 5,8 m | [NRC 5.3][n53] |
| Suwnica obrotowa pod kopułą | udźwig ok. 125 i 25 t | [NRC 5.3][n53] |
| Zbiornik reaktora EPR | 13 m, 500 t | [W] [WNN][rpv] |
| Wytwornica pary EPR, 4 sztuki | 25 m, 520 t | [W] [WNN][sg] |
| Pompa obiegowa, 4 sztuki | 8,7 m, 86 t, ok. 4,5 MW | [NRC 3.2][n32] |
| Stabilizator ciśnienia | ok. 16 m, śr. 2,5 m, 90 t | [W] [Dalton][dalton] |
| Basen na paliwo | 11,9 m głębokości, co najmniej 7 m wody nad kasetami | [NRC 17.1][n171] |
| Zbiornik HTR-PM | ok. 25 m, 700 t | [W] [WNN][htr] |

- W PWR basen jest w osobnym budynku, a kasety jadą do niego kanałem ([NRC 17.1][n171]).
- RBMK: płyta nad rdzeniem 17 m średnicy i 3 m grubości, ok. 2000 t; walczaki 2,6 × 31 m [W] ([Wikipedia][rbmk]). Maszyna do paliwa jeździ mostem nad płytą, a operator siedzi za ścianą [W] ([Ignalina][iae]). Wymiary hali i maszyny [?].

### Nastawnia

- Sala we Flamanville 3: konstrukcja 17,0 × 13,4 × 3,5 m, czyli ok. 228 m² ([Baudin][scmd]). Nie wiadomo, czy z zapleczem. Do prób pożarowych NRC użyła sali 18,3 × 12,2 × 6,1 m [W] ([NRC][cr4527]).
- Nowa: 4 stanowiska po 5 ekranów i jeden biurowy, jedno mniejsze z 4 ekranami, cztery wielkie obrazy na ścianie, osobno zapasowa strefa zwykłych przycisków i pulpit ciężkiej awarii. Zapasowej strefy mogą używać dwaj operatorzy, nadzorca i inżynier bezpieczeństwa ([EDF 17][edf17]).
- Stara: rząd tablic z lampkami, ok. 12 m przy bloku 200 MW i ok. 18 m przy 1200 MW [W] ([OSTI 1972][panel]).

### Rozdzielnia i podwórze

| Rzecz | Wymiar | Źródło |
|---|---|---|
| Transformator bloku | 3 jednofazowe po 700 MVA, ok. 400 t każdy | [W] [Hitachi][hit] |
| Pole 400 kV | przewody ok. 8 m nad ziemią, fazy co 4-7 m, pole ok. 15 m szer. | [?] [EEP][eep] |
| Diesle EPR | 4 duże i 2 małe innego typu | [EDF 8][edf8] |
| Budynki diesli | 2 osobne (Olkiluoto) | [Power Technology][ol3] |
| Mały diesel 4 MW | 8,5 × 2,5 × 2,5 m, 37 t | [W] materiał Caterpillar, bez linku |
| Pompownia | 3 pionowe pompy po 11,8 m³/s, rury 2,1 m, sita z oczkiem 9,5 mm | [NRC 14.3][n143] |
| Komin wentylacyjny | ok. 100 m (Olkiluoto) | [Power Technology][ol3] |
| Chłodnia | 160-180 m | [W] [Wikipedia][towers] |

**Najwięcej wrażenia za najmniej pracy [ocena]:** wał turbiny z suwnicą nad głową, wejście śluzą pod kopułę, basen z poświatą.

## 3. Co gra ma dziś

| Obszar | Co jest | Gdzie |
|---|---|---|
| Reaktory | basenowy, mały wojskowy, BWR, RBMK, PWR, okręt, HTR z kulami, CANDU, silnik statku | `plan.rs:72` |
| Części | 34 rodzaje, razem ze ścianą i łącznikiem rur | `plan.rs:20` |
| Zabezpieczenia | wtrysk, zbiornik pod azotem, diesel, akumulatory, filtr upustu, zawory bezpieczeństwa | `backup.rs:7`, `auto.rs:110` |
| Próby awarii | brak sieci, fala, pęknięta rura, pompy, najgorszy przypadek, zacięte pręty, ucieczka helu, noc w Czarnobylu | `trial.rs:19` |
| Dyżury | doba z zapotrzebowaniem, powolne usterki, trzy nagłe awarie, ekipa | `shift.rs:27`, `shift.rs:118`, `shift.rs:811` |
| Automatyka | reguły „gdy czujnik, to działanie” i programy gracza | `auto.rs:8`, `script.rs` |
| Paliwo | wzbogacenie, wypalanie, przestawianie, suwnica, basen, pojemniki, wypadek krytyczny | `fuel.rs`, `hall.rs` |
| Część parowa | turbina, turbina niskoprężna z osuszaczem, podgrzewacz, skraplacz, obejście | `regen.rs`, `dryer.rs`, `wet.rs` |
| Zlecenia | 10, od 150 do 3000 MW, z budżetem budowy | `order.rs:59` |
| Widok 3D | teren, hala, transformator z bramką, płot, parking, biurowiec | `web/vr/site.js` |

Pompa wtrysku napędzana parą z reaktora i akumulatorów już jest (`backup.rs:206`). Poniżej nie liczę jej jako braku.

## 4. Jest, ale działa inaczej niż naprawdę

| Co | W grze | Naprawdę | Rada |
|---|---|---|---|
| Czujniki | jeden kłamiący oszukuje automat i zabezpieczenia (`shift.rs:98`) | zwykle 4 kanały i głosowanie 2 z 4, więc jeden zepsuty nic nie zmienia [W] ([NRC][rps]) | zostawić w małym bloku, w większym sprzedawać „4 czujniki”; koszt średni |
| Druga droga wyłączenia CANDU | wylanie ciężkiej wody (`plant.rs:2450`) | dziś wtrysk gadolinu, a potem ok. doby czyszczenia wody przed startem [W] ([NUCENG][gad]) | zamienić; koszt mały, a dochodzi cena pomyłki |
| Zużycie własne | ok. 5%, tylko napis (`plant.rs:1885`) | miasto dostaje moc netto; ABWR: 1380 brutto, 1315 netto | zlecenia liczyć netto; koszt mały w kodzie, ale trzeba na nowo dobrać wszystkie zlecenia |
| Diesle | działają bez końca, gdy fala ich nie zaleje | mają zbiorniki paliwa i chłodzenie wodą, a chłodzenie też może stanąć ([NRC 14.2][n142]) | dodać paliwo tylko, gdy powstanie długi brak prądu |
| Obudowa PWR | pęka blisko ciśnienia projektowego | duże obudowy wytrzymują ok. dwa razy tyle (`docs/model.md`) | poprawić razem z punktem 6 listy |
| Wybuch wodoru jak w Fukushimie | po ok. 3 h | w bloku 1 po ok. 25 h (`docs/model.md`) | poprawić; dziś gracz ma za mało czasu na decyzję |
| Moc RBMK | 1117 MW | 1000 MW z tego samego ciepła (`docs/model.md`) | zostawić, poprawka psuje zlecenia |
| SCRAM po stanięciu pomp zasilających | ok. 55 s | nieco ponad 2 min, odczyt z wykresu (`docs/model.md`) | zostawić, bilans wody jest po stronie gry |
| Pęknięta rurka wytwornicy | naprawa podczas pracy | naprawia się po zatrzymaniu i schłodzeniu [ocena] | „zaślep przy remoncie”, razem z punktem 9 listy |

## 5. Porównanie układ po układzie

Przy każdym braku: po co jest, gdzie występuje, wartość i koszt. „Świadomie” znaczy, że `docs/model.md` albo recenzja 7 wymienia to jako uproszczenie.

### 5.1 Obieg pierwotny i chemia

**Brakuje całkiem**

- **Oczyszczanie wody.** Część wody z obiegu stale przechodzi przez filtry i złoża, które łapią rdzę i produkty rozpadu; w bloku Westinghouse ok. 17 m³/h ([NRC 4.1][n41]). PWR, BWR, CANDU, RBMK. Świadomie. Wartość mała: dodatkowa rura bez decyzji. Nie dodawać.
- **Uszczelnienia pomp obiegowych.** Wymagają stałego dopływu czystej wody ([NRC 4.1][n41]). Bez prądu uszczelnienie może puścić po 1-10 godzinach i woda ucieka z obiegu ([NRC 6.0][n60]). Wartość średnia jako skutek długiego braku prądu w PWR. Koszt mały: dziura `Break::Loop` już jest (`plant.rs:810`).
- **Skraplacz izolacyjny (BWR).** Zbiornik z wodą nad reaktorem, który skrapla parę bez pomp. Miał go blok 1 w Fukushimie, z wodą na ok. 8 godzin [W] ([raport japoński][icanps]). Połączyć z punktem 8 listy.

**Uproszczone**

- Bor, litowanie i wodór w wodzie: gra ma tylko bor (`plant.rs:2752`). Wystarczy.
- PWR ma jedną pętlę zamiast 2-4. Świadomie. W 3D warto pokazać cztery, w modelu nie.
- Naprężenia przy szybkim grzaniu: gra tylko ostrzega. Świadomie.

### 5.2 Układy bezpieczeństwa

**Brakuje całkiem**

- **Zraszanie i rekombinatory:** punkt 6. PWR, CANDU i BWR.
- **Chwytacz rdzenia:** punkt 7. EPR, nowe WWER.
- **Chłodzenie bez prądu:** punkt 8. AP1000, ESBWR, WWER-1200. WWER ma też bierne odbieranie ciepła przez wytwornice; trzy z czterech ciągów wystarczają na dobę lub dłużej [W] ([WNN][vvphr]).

**Uproszczone**

- **Wtrysk wysokiego i niskiego ciśnienia** to w grze jedna część. Prawdziwy wtrysk niskiego ciśnienia w PWR jest zarazem układem dochładzania ([NRC 5.1][n51]). Wartość rozdzielenia mała, bo gracz już rozumie „najpierw spuść ciśnienie”.
- **Osobne ciągi.** EPR ma cztery niezależne ([Wikipedia][epr], [W]). Gra pozwala postawić drugi wtrysk i diesel. Wystarczy.

### 5.3 Ciepło po wyłączeniu

**Brakuje całkiem**

- **Układ dochładzania (RHR).** Po SCRAM najpierw ciepło zabiera para, a w drugim etapie osobne pompy i wymiennik, aż do zimnego postoju ([NRC 5.1][n51]). PWR, BWR i większość innych. W grze droga „od gorącego do zimnego” nie istnieje, `cool_down()` ustawia od razu zimny stan (`plant.rs:1962`). Wartość średnia, potrzebna do uczciwego remontu (punkt 9). Koszt średni.
- **Zapasowe zasilanie wytwornic wodą.** Prawdziwy PWR ma na to pompy elektryczne i jedną napędzaną parą ([NRC 5.7][n57]), a woda pochodzi ze skończonego zbiornika. W grze ta woda się nie kończy. Wartość średnia przy długim braku prądu. Koszt mały.

### 5.4 Woda chłodząca

**Brakuje całkiem**

- **Obieg pośredni i osobna woda dla bezpieczeństwa.** Między promieniotwórczą wodą a rzeką jest jeszcze jeden obieg. Dwie niezależne pętle chłodzą też diesle, a zapas wody ma starczyć na 30 dni ([NRC 14.2][n142]). W grze jest ślad tego: silniki wtrysków mają wspólne chłodzenie (`backup.rs:161`). Wartość mała, dużo rur. Nie dodawać jako części.
- **Sita, śmieci i meduzy.** Kraty i sita chronią pompy ([NRC 14.3][n143]). W sierpniu 2025 meduzy zatrzymały cztery bloki w Gravelines [W] ([Al Jazeera][jelly]). Decyzja: zmniejszyć moc i płukać sita albo ciągnąć do końca. Obraz jest świetny. Koszt średni: model umie chłodzić morzem w każdym projekcie (`plan.rs:1597`), ale lista części pokazuje czerpnię tylko w okręcie (`app.rs:3125`), a rysunek zakłada dno kadłuba.
- **Mróz i susza:** ten sam mechanizm co upał, dodać tylko, gdy punkt 1 się sprawdzi.

**Uproszczone**

- „Nadmorskie miasto” stoi nad morzem, a musi mieć chłodnię (`order.rs:97`). Prawdziwe bloki nadmorskie biorą wodę z morza, np. Flamanville 3 ([EDF 10][edf10]). Czerpnia dałaby wybór: taniej i chłodniej, ale fala i meduzy.

### 5.5 Część turbinowa

**Brakuje całkiem**

- **Szybkie zawory i rozbieg:** punkt 3. Wszystkie typy z turbiną.
- **Przegrzewacz pary między turbinami.** Gra ma osuszacz, a prawdziwy blok dogrzewa jeszcze parę w dwóch stopniach ([NRC 7.3][n73]). Świadomie. Wartość mała: procent mocy, a osuszacz już uczy tego samego. Dobrze wygląda w 3D.
- **Odgazowywacz i oczyszczanie kondensatu.** Usuwają tlen i sól, które niszczą rurki. EPR ma jeden zbiornik odgazowywacza ([EDF 10][edf10]), stary blok Westinghouse odgazowuje wodę w skraplaczu ([NRC 7.2][n72]). Ciekawy wariant: morska woda przecieka do skraplacza i trzeba zwolnić. Dodać tylko razem z czerpnią morską.

**Uproszczone**

- Podgrzewacz jeden zamiast siedmiu stopni (EPR: 2 + 2 niskiego ciśnienia, odgazowywacz, 2 wysokiego, [EDF 10][edf10]). Świadomie i słusznie.
- Rozruch turbiny: 10 minut do pełnych obrotów (`plant.rs:2314`), bez wygrzewania wału, drgań krytycznych i obracarki. Dźwięk i obracarkę pokazać w 3D.
- Obejście turbiny jest, wydajności się nie wybiera. Przyda się w punkcie 4.

### 5.6 Generator, sieć i zasilanie

**Brakuje całkiem**

- **Częstotliwość sieci i praca na własne potrzeby:** punkt 4.
- **Transformator w projekcie 2D.** Podnosi napięcie z ok. 23 na 400 kV ([EDF 10][edf10]). W 3D już stoi. Pożar transformatora wyłączył Indian Point 3 w 2015 r., a olej spłynął do rzeki [W] ([WNYC][ip3]); podobny pożar towarzyszył trzęsieniu w Kashiwazaki-Kariwa w 2007 r. [W] ([TEPCO][kk]). Wartość: mocny widok 3D i powód nagłej utraty obciążenia, czyli wyzwalacz dla punktów 3 i 4. Koszt mały jako awaria, bez nowej części.
- **Drugie przyłącze.** Bloki mają osobną, zapasową linię z sieci ([EDF 8][edf8]). Dobra tania pozycja obok diesla. Wartość średnia, koszt mały.

**Uproszczone**

- Synchronizacja to jeden warunek na obroty (`plant.rs:2084`). Prawdziwa: wskazówka ma krążyć powoli, 1-3 obr/min, i łączy się ją we właściwej chwili ([NRC 6.0][n60]). To mała, przyjemna gra zręcznościowa do sterowni 3D. Koszt mały.
- Akumulatory 4 h (`backup.rs:118`); w bloku Westinghouse wymagano 2 h, a na drugim ciągu 30 minut ([NRC 6.0][n60]). Dobrze.

### 5.7 Paliwo

- **Uproszczone:** gospodarka paliwem ma wzbogacenie, przestawianie kaset i skok o miesiąc. Brakuje tylko tego, że postój ma cenę (punkt 9).
- **Uproszczone:** droga paliwa. W prawdziwym PWR basen jest w innym budynku. W 2D zostawić, w 3D pokazać kanał.
- **Dobrze:** basen, pojemniki i kilka lat stygnięcia. Według WNA paliwo leży pod wodą co najmniej 5 lat ([WNA][wna]).
- **Brakuje:** gadolin w paliwie, przerób i produkcja paliwa. Nie dodawać, to nie jest elektrownia.

### 5.8 Odpady i gazy

- **Brakuje: wstrzymywanie gazów.** W BWR ksenon i krypton zostają na węglu aktywnym, aż większość się rozpadnie, dopiero potem idą do komina [W] ([NRC][offgas]). Wartość mała na co dzień, dobra przy pękniętej koszulce: komin pokazuje, co się stało z paliwem. Koszt mały, dawka już jest (`dose.rs`).
- **Brakuje: zwykłe odpady** (filtry, ubrania, żywice). Ok. 90% objętości, a prawie cała promieniotwórczość jest w paliwie [W] ([WNA][wnaess]). Zdanie w opisie wystarczy.

### 5.9 Aparatura i nastawnia

- **Brakuje: rezerwowa nastawnia** (punkt 10) i **zapasowy pulpit** na wypadek awarii komputerów. EPR ma oba ([EDF 17][edf17]). Awaria ekranów na dyżurze, po której zostaje kilka wskazówek, byłaby tanią odmianą tego samego. Koszt mały.
- **Uproszczone:** czujniki (rozdział 4) i lista alarmów. Przy prawdziwej awarii alarmy przychodzą lawiną. Efekt do sterowni 3D: ściana lampek, z których ważna jest pierwsza.

### 5.10 Ludzie i zasady

- **Brakuje: próby okresowe** (punkt 5) i **remont** (punkt 9).
- **Brakuje: straż pożarna i podział na strefy.** Kable dwóch ciągów prowadzi się osobno, żeby jeden pożar nie zniszczył obu; nauczyło tego Browns Ferry [W] ([NEI][bfnei]). W edytorze byłoby to „nie stawiaj obu wtrysków obok siebie”. Reguła podobna do wysokiego diesla (`plan.rs:2050`). Wartość średnia, koszt średni.
- **Brakuje: ochrona radiologiczna ekipy.** Ekipa idzie na miejsce 3 minuty i nic jej nie grozi (`shift.rs:133`). Można dodać: przy pękniętym paliwie naprawa trwa dłużej, bo ludzie się zmieniają. Koszt mały.
- **Brakuje: ochrona fizyczna.** NRC co trzy lata sprawdza każdą elektrownię ćwiczonym atakiem [W] ([NRC][fof]). Nie dodawać: inna gra i zły temat. W 3D wystarczą brama i wartownia, które już stoją.

### 5.11 Trzęsienie, powódź, samolot

- **Jest:** trzęsienie i fala, a wysokość części decyduje, co przetrwa.
- **Uproszczone:** powódź przychodzi tylko jako fala. W Blayais w 1999 r. sztormowa woda przelała się przez wały i zalała pompy, a bloki straciły część zasilania [W] ([Wikipedia][blayais]). Wariant z zapowiedzią („za 6 godzin sztorm”) i wyborem, co osłonić, jest tani. Koszt mały.
- **Brakuje:** samolot. EPR ma podwójną obudowę, razem 2,6 m betonu [W] ([Wikipedia][epr]). Nie dodawać jako awarii. Grubość pokazać w śluzie 3D.

### 5.12 Budowa, eksploatacja, ekonomia, koniec

- **Brakuje: czas budowy.** Vogtle 3 i 4 kosztowały ponad 30 mld dolarów zamiast 14, a pierwszy blok ruszył 7 lat po terminie [W] ([EIA][vogtle]). Gra pyta tylko o budżet. Wartość mała bez całej kampanii.
- **Uproszczone: rozruch.** W PWR przed pierwszą mocą robi się poduszkę pary i grzeje obieg ciepłem samych pomp, ok. 28 °C na godzinę ([NRC 19.0][n190]). Gra ma własny rozruch od zera. Wystarczy.
- **Uproszczone: praca nadążna.** Dyżur ma dobę z zapotrzebowaniem. We Francji bloki zmieniają moc między ok. 50 a 100% i co chwilę poprawiają ją o ok. 2% za częstotliwością ([NEI][lf]). AP1000 zaprojektowano na cykl 100-50-100% w ciągu doby ([DCD][dcd]). Brakuje tylko narzędzia dla BWR (punkt 2).
- **Brakuje: cena prądu.** Najprościej jako skutek kampanii (punkt 9): zimą dzień postoju kosztuje więcej.
- **Brakuje: ogrzewanie miasta.** Haiyang w Chinach oddaje do 1134 MW ciepła [W] ([NEI][haiyang]). Zlecenie „Zimowe miasto” chciałoby prądu i ciepła: gracz dzieli parę między turbinę a rury do miasta. Prawdziwa nowa decyzja, a upust pary już jest. Koszt średni. **Pierwszy zapasowy kandydat do listy.**
- **Brakuje: rozbiórka.** W USA zwykle 300-400 mln dolarów na reaktor [W] ([NRC][decom]). Nie dodawać.

## 6. Osobliwości innych typów reaktorów

| Typ | Czego gra nie pokazuje | Czy warto |
|---|---|---|
| WWER | leżące wytwornice pary (`docs/iaea-przeglad.md`) i chwytacz rdzenia | leżąca wytwornica jako kształt części, koszt średni; typu nie dodawać |
| EPR | cztery ciągi, chwytacz, druga ściana | tylko chwytacz |
| AP1000, ESBWR | chłodzenie grawitacją i obiegiem naturalnym | punkt 8 |
| CANDU | gadolin; dwie maszyny do paliwa po obu stronach rdzenia, ok. 14 kanałów na tydzień [W] ([CNS][candu]) | gadolin tak; maszyny w 3D |
| RBMK | 4 walczaki, 8 pomp, ponad 1660 kanałów (`docs/model.md`) | tylko w 3D |
| HTR | wtargnięcie wody lub powietrza do gorącego grafitu (świadomie) | później, jako próba |
| Prędki na sód | całego typu nie ma | nie teraz: ostatnia recenzja radzi nie dokładać reaktorów |

## 7. Czego nie dokładać

- Rur bez decyzji: oczyszczania wody, obiegu pośredniego, siedmiu podgrzewaczy, uszczelnień jako osobnych części.
- Nowych reaktorów i nowych lekcji. `docs/recenzja-8.md` mówi to wprost.
- Ochrony fizycznej, samolotu, przerobu paliwa, rozbiórki.
- Pełnej ekonomii z cenami co godzinę. Jedna cena dnia postoju da to samo.

**Kolejność budowy [ocena].** Punkty 1 i 5 niezależnie, od razu. Punkt 3 przed 4, bo oba potrzebują prawdziwych obrotów. Punkty 6 i 7 razem, bo oba zmieniają obudowę i próbę „najgorszy przypadek”. Punkt 10 po sterowni 3D.

## 8. Czego nie udało się potwierdzić

- Wymiarów skraplacza i odgazowywacza oraz hali i maszyny przeładunkowej RBMK.
- Czy 17,0 × 13,4 m we Flamanville to sama sala sterowania.
- Odstępów w rozdzielni 400 kV: tylko źródła nieformalne.
- Objętości zbiorników AP1000: w wynikach nie było liczb wprost z dokumentacji.
- Jak często udaje się przejście na własne potrzeby. Znaleziony był tylko przebieg jednej nieudanej próby i cztery udane po poprawkach.
- Progu obrotów, przy którym turbina jest odcinana (często podaje się 110%), i zawodności diesli.
- Raport o wypadkach turbin, przepisy o samolotach i część dokumentów NRC odmówiły pobrania. Nie obchodziłem blokad, użyłem innych źródeł.
- Skutków w modelu gry: nie uruchamiałem gry ani testów. Zanim powstanie punkt 1, trzeba sprawdzić, przy ilu stopniach gotowe projekty tracą próżnię.

## 9. Źródła

NRC, podręcznik szkoleniowy Westinghouse: rozdziały 3.2, 4.1, 5.1, 5.3, 5.4, 5.7, 6.0, 7.2, 7.3, 14.2, 14.3, 17.1, 19.0 (linki niżej). EDF, raport bezpieczeństwa Flamanville 3, wersja publiczna 2023: rozdziały 8, 10, 17.

[n32]: https://www.nrc.gov/docs/ML1122/ML11223A213.pdf
[n41]: https://www.nrc.gov/docs/ML1122/ML11223A214.pdf
[n51]: https://www.nrc.gov/docs/ML1122/ML11223A381.pdf
[n53]: https://www.nrc.gov/docs/ML1122/ML11223A221.pdf
[n54]: https://www.nrc.gov/docs/ML1122/ML11223A222.pdf
[n57]: https://www.nrc.gov/docs/ML1122/ML11223A229.pdf
[n60]: https://www.nrc.gov/docs/ML1122/ML11223A234.pdf
[n72]: https://www.nrc.gov/docs/ML1122/ML11223A388.pdf
[n73]: https://www.nrc.gov/docs/ML1122/ML11223A247.pdf
[n142]: https://www.nrc.gov/docs/ML1122/ML11223A321.pdf
[n143]: https://www.nrc.gov/docs/ML1122/ML11223A322.pdf
[n171]: https://www.nrc.gov/docs/ML1122/ML11223A338.pdf
[n190]: https://www.nrc.gov/docs/ML1122/ML11223A342.pdf
[dcd]: https://www.nrc.gov/docs/ML1117/ML11171A330.pdf
[edf8]: https://reglementation-controle.asnr.fr/content/download/194135/file/8.%20Alimentation%20%C3%A9lectrique%20-%20Rapport%20de%20s%C3%BBret%C3%A9.pdf
[edf10]: https://reglementation-controle.asnr.fr/content/download/189838/file/10.%20Circuit%20vapeur%20et%20transformation%20de%20l%E2%80%99%C3%A9nergie%20-%20Rapport%20de%20s%C3%BBret%C3%A9.pdf
[edf17]: https://reglementation-controle.asnr.fr/content/download/194144/file/17.%20Interface%20homme-machine%20-%20Rapport%20de%20s%C3%BBret%C3%A9.pdf
[asnr]: https://recherche-expertise.asnr.fr/sites/default/files/2026-05/Avis-expertise-2026-00045.pdf
[csn]: https://www.csn.es/documents/d/portal-csn/2026-04-22-blackout-report-public-use-april-2025
[scia]: https://events.scia.net/events/UC-pdf/Baudin%20Chateauneuf%20-%20EPR%20Flamanville-lr.pdf
[scmd]: https://www.baudinchateauneuf.com/wp-content/uploads/2017/03/Salle-des-Commande-de-l%E2%80%99EPR-de-Flamanville-50.pdf
[ol3]: https://www.power-technology.com/projects/olkiluoto/
[wblack]: https://westinghousenuclear.com/media/3pipeoof/ap1000-station-blackout.pdf
[wnncc]: https://world-nuclear-news.org/articles/core-catcher-installed-at-leningrads-eighth-unit
[wna]: https://world-nuclear.org/information-library/nuclear-fuel-cycle/nuclear-waste/radioactive-waste-management
[wnaess]: https://world-nuclear.org/nuclear-essentials/what-is-nuclear-waste-and-what-do-we-do-with-it
[lf]: https://www.neimagazine.com/analysis/load-following-capabilities-of-npps/
[oene]: https://oenergetice.cz/en/nuclear-power/heat-curbs-nuclear-output-frances-edf-shuts-down-more-units
[euro]: https://www.euronews.com/2026/06/25/france-takes-nuclear-reactors-offline-amid-record-heatwave
[salem]: https://www.nrc.gov/docs/ML2009/ML20097D763.pdf
[edg1]: https://www.nrc.gov/docs/ML0108/ML010890441.pdf
[edg2]: https://www.nrc.gov/docs/ML1718/ML17187A475.pdf
[par]: https://en.wikipedia.org/wiki/Passive_autocatalytic_recombiner
[catch]: https://en.wikipedia.org/wiki/Core_catcher
[eia]: https://www.eia.gov/todayinenergy/detail.php?id=63624
[outage]: https://www.power-eng.com/operations-maintenance/outage-management/the-four-ps-of-outage-management/
[ansout]: https://www.ans.org/news/tag-nuclear%20plant%20outages/
[bf]: https://www.nrc.gov/reading-rm/doc-collections/gen-comm/bulletins/1975/bl75004a
[bfnei]: https://www.neimagazine.com/analysis/remembering-the-browns-ferry-fire-40-years-on-4578707/
[cr4527]: https://www.nrc.gov/reading-rm/doc-collections/nuregs/contract/cr4527/v2
[sizec]: https://world-nuclear-news.org/articles/contract-awarded-for-sizewell-c-turbines
[stator]: https://world-nuclear-news.org/articles/generator-stator-arrives-at-hinkley-point-c
[ge]: https://www.ge.com/news/reports/two-giant-steam-engines-each-named-arabelle-head-for-the-english-countryside
[msr]: https://www.arabellesolutions.com/our-technology/heat-exchangers/moisture-separator-reheaters
[n16]: https://en.wikipedia.org/wiki/Steam_generator_(nuclear_power)
[rbmkbook]: https://www.hwinfo.com/Chernobyl/Documents/mouldch02.pdf
[tric]: https://www.edf.fr/la-centrale-nucleaire-du-tricastin/les-actualites-de-la-centrale-nucleaire-du-tricastin/une-salle-des-machines-monumentale-au-coeur-de-la-centrale-du-tricastin
[rpv]: https://world-nuclear-news.org/articles/first-reactor-vessel-in-place-at-hinkley-point-c
[sg]: https://world-nuclear-news.org/Articles/Hinkley-Point-C-receives-heaviest-delivery-yet
[dalton]: https://dalton-nrs.manchester.ac.uk/parts/pressuriser.html
[htr]: https://world-nuclear-news.org/Articles/Reactor-vessel-delivered-for-China-s-first-HTR
[rbmk]: https://en.wikipedia.org/wiki/RBMK
[iae]: https://iae.lt/en/about-us/technical-data/fuel-handling-system/160
[panel]: https://www.osti.gov/biblio/4331512-integrated-control-room-system-nuclear-power-plant
[hit]: https://www.hitachienergy.com/news-and-events/customer-stories/successful-testing-of-the-1st-of-6-1-ph-700-mva-420-27kv-shell-gsu-transformer
[eep]: https://electrical-engineering-portal.com/influence-electric-field-clearances-ehv-ais-substation
[towers]: https://en.wikipedia.org/wiki/List_of_tallest_cooling_towers
[rps]: https://www.nrc.gov/docs/ML1125/ML11251A027.pdf
[gad]: https://ww.nuceng.ca/canteach-rev2/library/20044313.pdf
[icanps]: https://www.cas.go.jp/jp/seisaku/icanps/eng/120224Honbun04Eng.pdf
[epr]: https://en.wikipedia.org/wiki/EPR_(nuclear_reactor)
[vvphr]: https://wnn.world-nuclear.org/articles/russia-tests-passive-heat-removal-at-leningrad-ii
[jelly]: https://www.aljazeera.com/news/2025/8/12/swarm-of-jellyfish-forces-shutdown-at-french-nuclear-power-plant
[ip3]: https://wnyc.org/story/fire-at-indian-point-leads-to-oil-spill/
[kk]: https://www.tepco.co.jp/en/press/corp-com/release/betu07_e/images/070823e1.pdf
[offgas]: https://www.nrc.gov/docs/ML0615/ML061520400.pdf
[fof]: https://www.nrc.gov/regulations-legislation/fact-sheets-brochures/backgrounder-on-force-on-force-security-inspections
[blayais]: https://en.wikipedia.org/wiki/1999_Blayais_Nuclear_Power_Plant_flood
[vogtle]: https://www.eia.gov/todayinenergy/detail.php?id=61963
[haiyang]: https://www.neimagazine.com/?p=62067
[decom]: https://www.nrc.gov/reading-rm/doc-collections/fact-sheets/decommissioning.html
[candu]: https://proceedings.cns-snc.ca/index.php/pcns/article/download/5883/5882/5918
