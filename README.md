# Elektrownia

Symulator elektrowni atomowej w przekroju. Rysujesz ją jak w prostym CAD, uruchamiasz i patrzysz, jak pracuje. Albo co się dzieje, gdy coś pęknie.

*A nuclear power plant you draw like a blueprint, start, and watch in cross-section. English is built in: press L.*

## Uruchomienie

**Bez instalowania:** [zagraj w przeglądarce](https://bzoz.github.io/pplant-pub/), także na telefonie. Projekty zapisują się w pamięci przeglądarki. Widok realistyczny wymaga przeglądarki z WebGPU, schemat działa wszędzie. Gdyby obraz był pusty, dopisz `?gl` na końcu adresu.

*Play it in the browser, on a phone too: https://bzoz.github.io/pplant-pub/*

Gotowe wersje dla Windows, macOS i Linuksa są w zakładce [Releases](https://github.com/bzoz/pplant-pub/releases). Potrzebna jest karta graficzna z DirectX 12, Vulkanem albo Metalem.

- **Windows:** rozpakuj i uruchom `elektrownia.exe`. Program nie jest podpisany, więc system może ostrzec przed uruchomieniem.
- **macOS:** działa na Apple Silicon i Intelu. Program nie jest podpisany przez Apple, więc za pierwszym razem trzeba go dopuścić w Ustawieniach, w części Prywatność i ochrona. Skróty działają też z Cmd.
- **Linux:** rozpakuj i uruchom `./elektrownia`. Potrzebne są sterowniki Vulkan i ALSA.

Na co dzień gra powstaje w Windows 11. Pozostałe systemy sprawdzają tylko testy automatyczne.

Budowanie ze źródeł wymaga programu [Rust](https://rustup.rs), a w Linuksie także pakietu `libasound2-dev`:

```
cargo run --release
```

## Od czego zacząć

Najlepiej od **samouczka** na ekranie startowym. Siedemdziesiąt trzy krótkie lekcje podświetlają, co kliknąć, i od razu pokazują skutek. Są w dziesięciu rozdziałach:

- **Od czajnika do prądu**: zaczynasz od magicznego źródła ciepła, a kończysz na całej elektrowni i rozruchu od zera.
- **Części elektrowni**: obudowa bezpieczeństwa, generator i sieć, zawory, zasilanie awaryjne, pompy, zapasowa pompa, próby awarii, własne reguły automatyki i powiększanie elektrowni.
- **Rodzaje reaktorów**: PWR i bor, CANDU, okręt podwodny, reaktor z kulami, reaktor testowy i silnik statku kosmicznego.
- **Budowa reaktorów**: stabilizator ciśnienia, wytwornica i zapas wody złożone z pustych zbiorników, powiększanie PWR do 1600 MW, a potem CANDU, okręt podwodny, reaktor z kul i RBMK.
- **Paliwo**: ksenon, zużycie paliwa, koszulki i wzbogacenie, wymiana paliwa w hali, basen i wypadek krytyczny.
- **Wycieki**: dziura w basenie, pęknięta rura parowa, zasilająca i rurka wytwornicy, duży wyciek, CANDU bez wody w rurach i RBMK bez obudowy.
- **Awarie**: po czym poznać awarię i co zrobić po kolei. Ratowanie rdzenia, PWR bez prądu, wyrwany pręt w PWR, BWR, CANDU i HTR, wyciek na okręcie, stopiony rdzeń i skraplacz bez próżni.
- **Praca dla miasta**: pierwsze zlecenie z ceną i odbiorem, większe z surowszymi próbami, noc, w której miasto prawie nie chce prądu, ćwiczenia przed dyżurem, dyżury przy kulach, przy PWR i w CANDU oraz naprawa jednego z dwóch bloków w porze, gdy miasto obejdzie się bez niego.
- **Programowanie**: pierwszy program w Pythonie, potem program, który prowadzi moc za miastem, pilnuje skraplacza, a na końcu sam rozpoznaje dwie usterki i wzywa ekipę.
- **Wielkie wypadki**: Three Mile Island, Fukushima, ta sama awaria w dwóch elektrowniach, wybuch wodoru i Czarnobyl.

Trzy lekcje to **warsztaty**: budujesz tylko jeden element, a resztą zajmuje się magia. W warsztacie rdzenia widać, ile neutronów dodają i zabierają pręty, para, temperatura wody, wielkość rdzenia i paliwo. W warsztacie wytwornicy sprawdzasz, ile ciepła przejdzie przez wymiennik. W warsztacie sprawności wyciskasz z tego samego ciepła jak najwięcej prądu. Liczby dają te same wzory, co w całej grze.

Przycisk Wstecz pozwala przeczytać jeszcze raz poprzednie kroki. Potem weź pustą kartkę albo gotowy projekt:

| Projekt | Co pokazuje |
|---|---|
| Reaktor szkolny w basenie | Skok mocy gaśnie sam, bo gorące paliwo hamuje reakcję. |
| Reaktor testowy z pokrywą | Przy wyłączonym automacie wyrwany pręt podrywa pokrywę, jak w SL-1 w 1961 roku. |
| BWR | Elektrownia o mocy 1385 MW: para, turbina, skraplacz i chłodnia. Można powtórzyć awarię z Fukushimy i spróbować uratować rdzeń po tsunami. |
| PWR | Najczęstszy typ na świecie. Woda w reaktorze nie wrze, a parę robi wytwornica. Można powtórzyć awarię z Three Mile Island i spróbować ją zatrzymać. |
| RBMK | Dlaczego przycisk awaryjny w Czarnobylu wywołał wybuch. |
| CANDU, ciężka woda | Reaktor na uran bez wzbogacania. Wymienia paliwo w czasie pracy, a po awarii ratuje go zimna woda wokół rur. |
| Okręt podwodny | Jak zmieścić reaktor w kadłubie, chłodzić go morzem i płynąć cicho. |
| HTR, reaktor z kulami | Reaktor, który po wyłączeniu wszystkiego sam stygnie. |
| Silnik jądrowy statku | Reaktor, który zamiast prądu daje ciąg. Trzeba go chłodzić wodorem także po wyłączeniu. |

Przycisk **Rozruch** zaczyna od zimnego, wyłączonego reaktora i prowadzi krok po kroku do pełnej mocy. Można to zostawić automatowi albo samemu wyciągać pręty.

Po SCRAM można skasować blokadę i spróbować wrócić do pracy. RBMK po kilku godzinach postoju nie ruszy: ksenon pochłania za dużo neutronów.

Naczynie możesz zbudować ze ścian: dno i dwa boki trzymają wodę, a czwarta ściana u góry robi z niego szczelny zbiornik. Pozostałe elementy rysujesz, przeciągając od rogu do rogu. Każdy projekt można przerobić: przesuwać, powiększać, wstawiać pompy i zawory, przepinać rury. Rozmiar ma znaczenie: większy rdzeń daje więcej mocy, a mniejszy skraplacz gorzej trzyma próżnię.

Karta **Rdzeń** w czasie pracy pokazuje przekrój paliwa: gdzie jest moc, temperatura, para i ksenon oraz jak głęboko siedzi każdy pręt. W PWR bez automatu sterujesz też borem w wodzie.

## Paliwo

Zaznacz rdzeń w projekcie i ustaw **wzbogacenie**. Słabe paliwo nie utrzyma pełnej mocy, a okrętowe pracuje dziesiątki lat i nie boi się ksenonu, ale gorzej hamuje, gdy się rozgrzeje. RBMK z paliwem 2,4% przetrwa noc, która zniszczyła Czarnobyl.

Tam też wybierasz **koszulki**, czyli rurki, w których siedzi paliwo. Cyrkon nie przeszkadza neutronom, ale w wypadku płonie i robi wodór. Stal zabiera neutrony, więc wymaga mocniejszego paliwa. Ceramika jest najbezpieczniejsza i kosztuje 150 mln zł z budżetu na zabezpieczenia. W RBMK możesz jeszcze zdjąć z prętów **grafitowe końcówki** i powtórzyć noc w Czarnobylu.

W czasie pracy otwórz kartę **Rdzeń** i zakładkę **Zużycie**. Przycisk **Miesiąc pracy** przeskakuje trzydzieści dób. Gdy paliwo się kończy, trzeba je wymienić:

- **RBMK i CANDU** robią to w czasie pracy. Kliknij kolumnę, a maszyna przy reaktorze włoży świeże paliwo. W RBMK możesz też wymienić kasetę ręcznie w hali paliwa.
- **Reaktory z pokrywą i basenowy** trzeba wyłączyć i otworzyć w **hali paliwa**.

### Hala paliwa

Przycisk **Hala paliwa** otwiera przekrój hali: reaktor, basen, dostawę i plac. Sterujesz suwnicą. Kliknij miejsce, a hak tam pojedzie; kliknij drugi raz, a chwyci albo puści. Działają też strzałki i spacja.

1. **Otwórz reaktor** i zdejmij z niego części po kolei. W BWR to płyta osłonowa, pokrywa, osuszacz i separator pary. Gdy pokrywa stoi z boku, szyb zalewa woda, bo tylko ona osłania ludzi przed promieniowaniem.
2. Świeże kasety z dostawy najpierw postaw w basenie. Najciemniejsze kasety z rdzenia odłóż do basenu, a na ich miejsce wstaw zielone.
3. Odstaw części w odwrotnej kolejności, zamknij reaktor i zrób rozruch.

Basen ma 16 miejsc. Najstarsze, już chłodne kasety włóż do **pojemnika** i wywieź na plac, gdzie chłodzi je samo powietrze.

Uważaj na licznik **mnożenia neutronów**. Dwie świeże kasety obok siebie są jeszcze bezpieczne, trzy już nie: reakcja rusza w basenie i masz **wypadek krytyczny**. Zostawiaj puste miejsca albo użyj stojaka z płytami boru. Gdy jednak błyśnie, odsuń kasetę albo wlej bor.

## Próby awarii

Do projektu możesz dołożyć **zabezpieczenia**: generator awaryjny, akumulatory, zbiornik pod azotem, filtr upustu i drugi wtrysk. Każde kosztuje. Wtrysk to zbiornik z wodą, pompa i zawór na rurze do reaktora. Zapas w zbiorniku ubywa, a gdy się skończy, pompa bierze wodę z dna obudowy. Przycisk **Próby awarii** przeprowadza elektrownię przez pięć wypadków, między innymi zanik sieci i tsunami, i mówi, co zawiodło.

Gotowy BWR zdaje dwie próby z pięciu, bo jego jedyny generator stoi w piwnicy, jak w Fukushimie. Da się zdać wszystkie i zmieścić w budżecie.

## Gdy coś się zepsuje

Awarię wywołasz przyciskiem po lewej albo klikając rurę. W czasie awarii panel **Co zrobić** podaje następny ruch, na przykład kiedy wcisnąć SCRAM, otworzyć obejście turbiny albo wyłączyć wtrysk. Tych samych ruchów uczą lekcje z rozdziałów Wycieki i Awarie. Podpowiedzi nie ma na dyżurze ani w scenariuszu Fukushima: tam radzisz sobie sam.

Pompy tłoczą wodę, a nie parę. Gdy reaktor traci wodę i zaczyna wrzeć, przy pompie zobaczysz napis **zasysa parę**: drży, hałasuje i daje coraz mniej wody.

## Stabilizator ciśnienia

W reaktorach PWR, CANDU i na okręcie kliknij stabilizator na rysunku. Zwykle pilnuje go automat. Możesz też przejąć go sam: grzałki podnoszą ciśnienie, prysznic je obniża, a dwa zawory dopuszczają albo upuszczają wodę. Najłatwiej nauczyć się tego w lekcji **Stabilizator ciśnienia**.

## Budowanie z części

Elementy z listy możesz też złożyć samodzielnie. Postaw pusty zbiornik ciśnieniowy albo narysuj go z czterech ścian, a potem włóż coś do środka:

- rurki: wytwornica pary (zbiornik stojący), skraplacz albo wymiennik ciepła (leżący),
- grzałka: stabilizator ciśnienia,
- azot: zbiornik pod azotem,
- pompa: wtrysk awaryjny, od razu z pompą i zaworem na rurze. Sam połącz go z reaktorem.

## Okręt podwodny

To okręt z rakietami balistycznymi, wzorowany na amerykańskim typie Ohio: 170 metrów i 24 wyrzutnie. Cały nie mieści się na ekranie. Kliknij miejsce na małym rysunku nad kadłubem, żeby je obejrzeć.

Elektrownia stoi między dwiema grodziami i nic nie może wystawać poza kadłub. Zamiast chłodni jest **czerpnia morska** w dnie. Para dzieli się między dwie turbiny: duża przez przekładnię kręci śrubą, a mała robi prąd. Suwak mocy steruje więc prędkością. Przy małej mocy zatrzymaj pompę obiegową: woda krąży wtedy sama, a okręt cichnie.

## Reaktor na ciężką wodę

Zwykła woda łapie część neutronów, więc jej reaktory potrzebują wzbogaconego uranu. Ciężka woda prawie tego nie robi i wystarcza uran prosto z kopalni. Paliwo siedzi w setkach rur, a wokół nich stoi osobny zbiornik zimnej ciężkiej wody, czyli **moderator**.

Są dwie rzeczy do wypróbowania:

- **Zacięte pręty**, potem SCRAM i **Wylej moderator**. Pręty nie wpadną, ale bez ciężkiej wody reakcja zgaśnie. Tak w 1952 roku zatrzymano kanadyjski reaktor NRX.
- Pęknięta rura bez wtrysku. Rdzeń się nie stopi, bo gorące rury oddadzą ciepło moderatorowi. Bez prądu moderator zacznie wrzeć i po wielu godzinach go zabraknie. Wylany nie pomoże wcale.

## Reaktor z kulami

Paliwo siedzi w grafitowych kulach, a zamiast wody chłodzi je hel. Przycisk **Wyłącz wszystko** zatrzymuje dmuchawę, pompy i automat, a pręty zostawia tam, gdzie były. Kule same gaszą reakcję, a ciepło wychodzi przez ścianę zbiornika. Najcieplej jest po kilkunastu godzinach, więc przyspiesz czas do 600×.

Pęknięta rura z helem też nie niszczy paliwa. Uda się to dopiero wtedy, gdy zrobisz złoże szersze albo mocniejsze: ciepło nie zdąży wtedy dojść do ściany. Projekt ostrzega, kiedy to grozi.

## Silnik statku kosmicznego

Rdzeń nie spala wodoru, tylko go rozgrzewa, a gorący gaz ucieka dyszą i pcha statek. Ten sam wodór po drodze chłodzi dyszę i reflektor oraz kręci turbopompą. Zamiast prętów są tu obrotowe **bębny** z borem wokół rdzenia, a zamiast prądu **ciąg** i **impuls właściwy**, który mówi, jak dobrze silnik wykorzystuje wodór. Paliwa się nie wymienia: wodór kończy się o wiele wcześniej niż uran.

Przy rozruchu najpierw otwórz **Zawór wodoru** i poczekaj, aż rury ostygną, a dopiero potem włącz **Turbopompę**, bo pary nie umie tłoczyć. Po SCRAM automat przepuszcza jeszcze trochę wodoru, bo rdzeń dalej się grzeje. Bez automatu pilnujesz tego sam. Do wypróbowania są: turbopompa, która staje, zacięty bęben, wyciek wodoru, zacięty zawór i za szybki rozruch, od którego pęka paliwo.

## Dyżur

Gdy znasz już podstawy, weź **dyżur** z ekranu startowego: jedną dobę w BWR. Dyżur czeka też na końcu każdego zlecenia, a w PWR, CANDU i HTR psuje się co innego. Miasto chce raz więcej, raz mniej prądu, a Ty prowadzisz moc za żółtą linią na wykresie. Gdy zabraknie prądu, w widoku realistycznym gasną okna w mieście.

W ciągu doby psuje się jedno urządzenie i gra tego nie zapowiada. Panel dalej pokazuje, że wszystko jest w porządku, ale rysunek i pozostałe wskaźniki mówią prawdę. Gdy zgadniesz, co zawiodło, wyślij tam ekipę. Sprawdzenie trwa 20 minut, a wyprawy na próżno kosztują kolejno 10, 35 i 60 punktów. Jedną pomyłkę odrobisz, po dwóch dyżuru już nie zaliczysz. Bez znalezienia usterki dyżuru nie zaliczysz. Na końcu dostajesz ocenę do 100 punktów i wyjaśnienie, po czym można było poznać usterkę.

## Program w Pythonie

Na stronie **Automatyka → Program** wybierzesz gotowy program, który co sekundę czyta wskaźniki i ustawia moc. Własny program może też nastawiać bor, włączać i zatrzymywać pompy oraz wysyłać ekipę na dyżurze. Kod zmienisz od razu w grze, na komputerze i na telefonie: błąd widać przy linii, a nowa wersja rusza dopiero po naciśnięciu **Uruchom zmiany**. Twój program zostaje w projekcie, także gdy wybierzesz gotowy. Język i wskaźniki opisuje [docs/program.md](docs/program.md).

**Doba na próbę** na tej samej stronie sprawdza program bez czekania: prowadzi on Twoją elektrownię przez kilka dób, w każdej psuje się co innego, a w ostatniej dwie rzeczy naraz. Obok widzisz wyniki bez programu i z programem wzorcowym. Na prawdziwym dyżurze i w zleceniach program ma własny najlepszy wynik. Zlecenia za Ciebie nie zaliczy, ale jeśli tylko patrzy i pisze, wynik zostaje Twój.

## Zlecenia

Część **Zlecenia** na górze ekranu startowego to budowa coraz większych elektrowni: BWR 450, 1350 i 2000 MW, PWR 950 i 1600 MW, CANDU 650 MW i HTR 150 MW, a na końcu 3000 MW z dwóch bloków. Miasto podaje rodzaj reaktora, moc i budżet, a Ty przerabiasz gotowca, aż zmieści się w cenie i zda próby. Tu kosztuje każdy element, nie tylko zabezpieczenia. Obok zamówionego prądu widzisz przewidywany i to, co go ogranicza, a pod spodem próby, które zrobi miasto. **Cennik** w panelu projektu zaczyna się od najdroższego: kliknij pozycję, a gra zaznaczy ten element. Gdy zbiornik albo obudowa są o wiele za duże na swój rdzeń, przeczytasz o tym pod cennikiem. Zbyt małej obudowy miasto nie przyjmie: przy awarii rozszczelniłoby ją ciśnienie. Potem **Odbiór** sprawdza pracę pełną mocą i wybrane awarie, a na koniec czeka dyżur we własnej elektrowni. Dobry wynik dyżuru daje premię do następnego budżetu, a do tego przechodzi 30% pieniędzy zaoszczędzonych na zaliczonym projekcie, najwyżej 150 mln zł. Karta zlecenia pamięta osobno najlepszy wynik i najniższą cenę, więc możesz raz zbudować bezpiecznie, a raz tanio. Porażka nic nie kosztuje.

W zleceniach na 950 MW i więcej (poza Aglomeracją) w co drugim dyżurze zamiast ukrytej usterki przychodzi **nagła awaria**: znika sieć i diesel nie rusza, pęka rura i wtrysk nie rusza albo w BWR staje dopływ wody. Czas sam zwalnia do 1×, prąd przestaje się liczyć, a ty przez 4 godziny ratujesz rdzeń. Ekipa naprawi w 20 minut diesla albo wtrysk, a w BWR masz też zawory i wozy strażackie. Ten sam ruch ratuje projekt ze zbiornikiem z azotem, a topi taki, który ma tylko drugi wtrysk. Gdy steruje program, nagłych awarii nie ma.

Poza pierwszym zleceniem i Aglomeracją żółta linia na wykresie to tylko **prognoza**. Prawdziwe miasto trzy razy na dobę przez kilka godzin chce wyraźnie więcej albo mniej, więc patrz na liczbę obok wykresu. Od 950 MW usterki mogą być dwie, a gdy steruje program, zawsze są dwie.

We wszystkich zleceniach poza pierwszym i Aglomeracją może też **stanąć jedna pompa**. Miasto dalej chce prądu, więc liczy się to, co zbudowano. Trzy pompy po 50% nawet tego nie odczują. Dwie po 50% w obiegu chłodzenia też wystarczą, a przy wodzie zasilającej trzeba od razu zmniejszyć moc, i nie w każdym reaktorze to pomoże. Jedyna pompa wyłącza reaktor: to kosztuje 30 punktów, a dyżur kończy się po godzinie. Ekipa naprawia pompę w 20 minut, także w czasie pracy bloku. Każda następna pompa w tym samym obiegu kosztuje dodatkowo 15 mln zł, a panel pompy mówi, co zostanie, gdy się zepsuje.

**Aglomeracja: 3000 MW** to zadanie dodatkowe, niepotrzebne do ukończenia zleceń: dwa BWR dla jednego miasta. Każdy blok ma własny projekt i własne próby, a moc i cena liczą się razem. Bloki mogą być różne, ale każdy musi dać co najmniej 1200 MW. Między blokami przełączasz się zakładkami nad rysunkiem albo klawiszem Tab, a **Taki sam jak blok 1** kopiuje gotowy projekt. Na dyżurze pracują oba naraz i w jednym coś się psuje. Ekipa jest jedna i naprawia dopiero wtedy, gdy zmniejszysz moc chorego bloku poniżej 15%, a naprawa trwa 4 godziny. Zatrzymasz go od razu, na wieczornym szczycie, czy poczekasz do nocy, choć usterka rośnie? Zakładka drugiego bloku cały czas pokazuje jego prąd i stan, a jego moc zmienisz bez przełączania.

## Klawisze

| Klawisz | Działanie |
|---|---|
| Spacja | uruchom albo zatrzymaj czas |
| 1, 2, 3, 4 | tempo 1×, 10×, 60×, 600× |
| Tab | drugi blok, gdy elektrownia ma dwa |
| V | schemat albo widok realistyczny |
| S | SCRAM, czyli natychmiastowe wsunięcie prętów |
| Strzałki, spacja | w hali paliwa: sąsiednie miejsce, chwyć albo puść |
| F, R, Del | odwróć, obróć, usuń zaznaczony element |
| Ctrl+Z, Ctrl+Y, Ctrl+S | cofnij, ponów, zapisz projekt |
| L, H, F11 | język, HDR, pełny ekran |

Zmiany, których jeszcze nie zapisano, gra sama odkłada na dysk. Czekają na liście „Twoje projekty” z podpisem „niezapisany”.

## Skąd biorą się liczby

Elektrownię liczą wzory: bilans masy i ciepła, tablice parowe i kinetyka reaktora. Obraz tylko je pokazuje. Kliknij wskaźnik po prawej, aby zobaczyć jego wzór z podstawionymi wartościami. Opis modelu, źródła i uproszczenia są w [docs/model.md](docs/model.md).

Woda i para na rysunku są zrobione z małych kwadratów, z których każdy się rusza: woda opada i miesza się, pęcherze płyną w górę, a para dochodzi do najbliższego zamkniętego zaworu. Poziom, temperaturę i przepływ podaje im model. Gdy komputer nie nadąża, kwadraty robią się większe.

Pompa musi stać niżej niż lustro wody, którą ciągnie. Stojąca wyżej zasysa powietrze i nic nie pompuje, a projekt o tym ostrzega.

W widoku realistycznym para, dym, ogień i światło są liczone na karcie graficznej piksel po pikselu. Służą tylko do patrzenia: nie zmieniają żadnej liczby na wskaźnikach.

To program do nauki i zabawy. Nie nadaje się do projektowania ani oceny prawdziwych instalacji.

## Dlaczego gra zbudowana ze źródeł brzmi inaczej

Programy z [Releases](https://github.com/bzoz/pplant-pub/releases) i gra zbudowana z tego repo różnią się tylko dźwiękami:

| | Dźwięki | Licencja dźwięków |
|---|---|---|
| Kod w tym repo | policzone z wzorów przez [tools/synteza.py](tools/synteza.py), bez nagrań i bez modeli AI | [MIT](LICENSE), rób z nimi, co chcesz |
| Gotowe programy z Releases i gra w przeglądarce | wygenerowane w ElevenLabs i wbudowane w grę | [tylko jako część gry](docs/dzwieki-w-programach.md) |

Warunki ElevenLabs pozwalają wbudować dźwięki w grę, ale nie pozwalają udostępniać ich jako osobnych plików. Dlatego nie ma ich w repo.

*The ready-made builds in Releases and the browser version contain sound effects generated with ElevenLabs. Their terms allow the sounds inside a game but not as separate files, so this repository ships its own synthesised sounds instead. Everything else is identical.*

## Licencja

Kod i dźwięki z tego repo są na licencji [MIT](LICENSE). Czcionka Barlow ma własną licencję, [OFL](assets/font/OFL.txt).
