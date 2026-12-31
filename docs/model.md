# Model

Kod: `src/plant.rs` (elektrownia), `src/steam.rs` (woda i para), `src/lattice.rs` (siatka rdzenia), `src/plan.rs` (z rysunku na liczby).
Krok czasu wynosi 0,01 s.

## Co jest liczone

- **Zbiornik i skraplacz**: masa, energia i objętość wody z parą w równowadze. Z nich wychodzi ciśnienie, temperatura i poziom.
- **Rdzeń**: siatka, której rozmiar zależy od wielkości rdzenia. Każda komórka ma własną moc, temperaturę paliwa, udział pary, ksenon i utlenienie koszulek. Szczegóły niżej.
- **Wysokość mocy**: kinetyka z sześcioma grupami neutronów opóźnionych, wspólna dla całego rdzenia.
- **Bor (PWR)**: ilość boru w obiegu liczona z bilansu. Rozcieńcza go czysta woda, dodaje stężony roztwór albo wtrysk awaryjny. Przy pełnej mocy jest go 800 ppm, a 1 ppm zabiera 10 pcm.
- **Obieg pierwotny PWR**: woda w pętli, poduszka pary w stabilizatorze i wymiana ciepła w wytwornicy. Gdy ciśnienie spadnie do punktu wrzenia, cały obieg jest liczony jako mieszanina wody i pary. Poniżej 20 barów, czyli w wychłodzonym obiegu, grzałki stabilizatora są odłączone, żeby nie podnosiły ciśnienia z powrotem.
- **Większy PWR**: szerszy rdzeń potrzebuje proporcjonalnie więcej wody. Ta sama pompa obiegowa daje jej wtedy za mało, wytwornica odbiera ciepło gorzej i woda w reaktorze jest gorętsza. Większa wytwornica to także więcej wody w obiegu: przyjęto, że w gotowym projekcie jest w niej 40% tej wody. Dlatego do większej wytwornicy trzeba większego stabilizatora. Wydajność pompy i wytwornicy liczy się razem: mocna pompa pomaga małej wytwornicy i odwrotnie.
- **Stan na początku**: elektrownia zaczyna w równowadze przy pełnej mocy (`Spec::balance`). Przepływ pary, jej ciśnienie, temperatura wody zasilającej i wody w reaktorze oraz próżnia wynikają z rozmiarów części. PWR z wytwornicą szerszą o 70% zaczyna więc od wody 289 °C, a gotowy od 305 °C. Gdy równowagi nie ma, elektrownia zaczyna od stanu gotowego projektu i widać, jak awaria narasta. Skraplacz, który ma być cieplejszy niż w gotowym projekcie, też nagrzewa się dopiero w czasie pracy.
- **Uwagi w Sprawdzeniu projektu**: liczą się z tej samej równowagi co stan na początku, a nie z osobnych progów. Uwaga pojawia się, gdy woda zasilająca nie nadąża, turbina nie przyjmie całej pary, próżnia będzie za słaba albo woda w reaktorze PWR zaczęłaby wrzeć. Test `tests/siatka.rs` porównuje uwagi z godziną pracy blisko dwustu projektów PWR i BWR.
- **Za duża turbina**: pracuje przy przymkniętym zaworze i słabiej podgrzewa wodę zasilającą, więc prądu jest mniej niż z turbiny na miarę. BWR z turbiną trzy razy za dużą trzyma pełną moc i daje 1277 zamiast 1385 MW.
- **Podgrzewacz wody** (`src/regen.rs`): zwykła turbina ma już w sobie dwa małe podgrzewacze i grzeje wodę do ok. 215 °C. Wzór na jej pracę odejmuje za to 168 kJ z kilograma pary, a z tablic wychodzi 170 kJ dla dwóch stopni na turbinie o sprawności 90%. Podgrzewacz gracza jest trzecim, najgorętszym stopniem. Para na upuście ma najwyżej 27 barów (0,6 ciśnienia przed turbiną, jeżeli to mniej) i skrapla się w 228 °C. Dwa wbudowane stopnie grzeją wtedy wodę do niższej temperatury, więc biorą parę, która zdążyła już więcej popracować. Zysk to różnica pracy traconej przez parę z upustów w obu układach, policzona z tablic: suma energii się zgadza, a stare projekty bez podgrzewacza liczą się dokładnie tak jak dotąd.
  - Zysk przy tej samej mocy reaktora i podgrzewaczu na miarę: BWR 1385 → 1405 MW (+1,5%), PWR 963 → 980 MW (+1,8%), CANDU 687 → 697 MW (+1,4%), RBMK 1116 → 1136 MW (+1,4%), HTR +1,0%. Połowę mniejszy daje połowę zysku, a dwa razy większy tylko 0,1–0,4% więcej. Woda wraca do reaktora z 222 zamiast 216 °C. Prawdziwy dodatkowy stopień daje podobnie: w podręcznikach obieg z podgrzewem zyskuje najwięcej na pierwszych stopniach, a każdy następny dokłada ok. 1–2%.
  - Podgrzewacz bierze prawie 10% pary. Za upustem płynie jej mniej i ciśnienie tam spada, więc przód turbiny może przyjąć o ok. 2% więcej (prawo Stodoli). Przy małej mocy ciśnienie na upuście spada razem z przepływem i podgrzewacz przestaje pomagać.
  - Skropliny wracają do wody wewnątrz elementu, małą pompką, więc nie mają osobnej rury. Na rysunku cały podgrzew od skraplacza widać tylko w tym elemencie i w rurze przed nim.
- **Turbina niskoprężna z osuszaczem** (`src/dryer.rs`): nasycona para skrapla się już w turbinie. Przy 70 barach na jej końcu 27% to woda, a krople hamują łopatki: na każdy procent wilgoci pół procenta pracy (wzór Baumanna, ostrożny współczynnik 0,5; dawniej podawano 1). Osuszacz stoi tam, gdzie zostało 15% ciśnienia (ok. 11 barów), zabiera 95% kropel i 3% ciśnienia. Na końcu zostaje 18% wody. Zysk to różnica średniej wilgoci w drugiej części rozprężania razy udział tej części w pracy (ok. 60%). Woda z osuszacza grzeje wodę zasilającą wewnątrz elementu i zastępuje parę z wbudowanych upustów, więc przyjęto, że nic nie dodaje i nic nie zabiera.
  - Zysk przy tej samej mocy reaktora: BWR 1385 → 1441 MW (+3,8%), PWR 963 → 998 MW (+3,6%), CANDU 687 → 710 MW (+3,3%), RBMK 1116 → 1158 MW (+3,8%), HTR 0, bo jego przegrzana para jest sucha. Razem z podgrzewaczem BWR daje 1459 MW (+5,4%, sprawność 37,2%), a PWR 1016 MW (+5,6%, 36,8%). To tyle, ile mają największe nowe bloki (EPR ok. 37%). Zwykła turbina bez modułu liczy się tak jak dotąd.
  - Dwie turbiny razem przepuszczają do 1,7 raza więcej pary niż sama pierwsza, bo największe łopatki, z końca rozprężania, są w module (liczba przyjęta dla gry). Ogranicza mniejsza z nich. Dysze dobiera się do rdzenia, więc zapas nie pogarsza podgrzewu wody, tak jak robi to sama za duża turbina.
  - Nie ma przegrzewacza, który w prawdziwej elektrowni stoi za osuszaczem. Wymagałby osobnej rury ze świeżą parą, a sprawność poprawia tylko trochę, więc przytłaczałby rysunek. Prawdziwe bloki mają też dwa lub trzy moduły niskoprężne, każdy rozprężający parę w obie strony; tu jest jeden.
  - Budżety: 1600 MW 3600 (rozbudowa 1205), 2000 MW 3770 (rozbudowa 895). Wzorzec z nowymi częściami i zaworem na upuście kosztuje 3447 i 3619 (1157 i 856), a taki sam bez nich 3628 i 3787 (1337 i 1024), czyli się nie mieści.
- **Woda w turbinie** (`src/wet.rs`): dwie usterki nowych części. Obie niszczą turbinę, ale nie rdzeń. Osobno można je wywołać przyciskiem awarii, a na dyżurze przychodzą same.
  - Podgrzewacz: z pękniętych rurek tryska do 1,2% wody zasilającej, a pompka zabiera ponad zwykłe skropliny tylko 0,3%. Płaszcz wypełnia się w ok. 50 minut (przepływ pary przez 27 s). Zalane rurki nie grzeją, więc woda do reaktora stygnie z 222 do 214 °C. Pełny płaszcz oddaje nadmiar rurą upustu do turbiny. Po godzinie największego strumienia łopatki są połamane. Zatrzymuje to zamknięty zawór na upuście, wyłączona turbina albo wyłączony reaktor. Zostaje wtedy strata ok. 1% prądu.
  - Osuszacz: odpływ ma 20% zapasu i zatyka się w 75%. Pełny osuszacz oddaje parze to, czego nie zdąży odprowadzić, więc wody w parze przybywa z 18–19 do ok. 29%. Krople ścierają długie łopatki, przy pełnej mocy w ok. 3 godziny od wypełnienia. Przy mocy zadanej 25% resztka odpływu wystarcza.
  - Drgania łożysk: zwykle 1,8 mm/s, z wodą w turbinie ok. 7, a przy 18 turbina się rozpada. Od 6 gra ostrzega i zwalnia czas. Woda z podgrzewacza zgina wał. Urwana łopatka przebija kadłub, powietrze wpada do skraplacza, a w generatorze zapala się wodór. Wzorem jest pożar w Narorze w 1993 roku, ale tam łopatki pękły ze zmęczenia metalu.
  - Uproszczenia: w prawdziwej elektrowni zawór na upuście zamyka automat, a turbinę odcina czujnik drgań. Tu robi to gracz, ekipa albo program. Prawdziwa erozja trwa miesiące. Czasy, zapas pompki i próg drgań są przyjęte dla gry. Wodę, która stoi w płaszczu, uzupełnia zwykła dolewka.
- **Stabilizator ręcznie**: w PWR grzałki 1,8 MW, prysznic 30 kg/s, dopływ i upust po 12 kg/s, w innych reaktorach w proporcji do mocy. Bez prądu nie działają. Liczby są przyjęte tak, żeby skutek było widać w kilka minut.
- **Kran nad czajnikiem**: pełny czajnik w 15 s, a nadmiar się przelewa.
- **Jod i ksenon**: jod-135 rozpada się w ksenon-135, a ten pochłania neutrony, aż się wypali albo rozpadnie. Szczyt wypada 7–11 godzin po wyłączeniu.
- **Rozruch**: reaktor od poziomu źródła neutronów, grzanie najwyżej 55 °C/h, upust puchnącej wody, rozpędzanie turbiny przez 10 minut i synchronizacja z siecią.
- **Ciepło powyłączeniowe**: pięć składników o różnym czasie zaniku, takie same w każdym reaktorze. Zaraz po wyłączeniu to 6% mocy, po godzinie ok. 1,3%, po dobie 0,46%, po trzech dobach 0,26%.
- **Turbina**: przepływ zależny od różnicy ciśnień, rozprężanie izentropowe i sprawność 0,862.
- **Chłodzenie**: skraplacz, obieg wody i chłodnia, z bezwładnością cieplną. W reaktorze basenowym obieg basenu i obieg chłodni to dwa osobne przepływy, każdy z własną pompą.
- **Promieniotwórczość poza paliwem**: ułamek lotnych produktów rozpadu, który wyszedł z paliwa, i jego droga: woda reaktora, obudowa, powietrze na zewnątrz. Mierniki stoją w obudowie i przy ogrodzeniu, a nie w rdzeniu.
- **Wyciek**: przepływ zależy od pola dziury i ciśnienia. Zawór między reaktorem a dziurą go zatrzymuje.
- **Odsłonięty rdzeń**: piętra nad wodą nagrzewają się, koszulki utleniają się w parze i powstaje wodór. Każda komórka topi się osobno. Przegrzane paliwo po zalaniu stygnie powoli, bo oddziela je warstwa pary. Gdy dość wodoru ucieknie z obudowy, wybucha.
- **Suchy zbiornik**: para bez wody grzeje się ponad temperaturę wrzenia. Jej ciśnienie i ciepło właściwe dobrano do tablic parowych przy 10-150 bar, więc wyschnięcie nie daje skoku ciśnienia. Zawór wypuszcza parę tak gorącą, jaka jest w obiegu.
- **Obudowa bezpieczeństwa**: ciśnienie to powietrze, para nad wodą na dnie oraz para i wodór z awarii. BWR, CANDU i przedział okrętu mają na dnie basen. PWR ma w pracy suchą podłogę, a woda zbiera się na niej dopiero po wycieku, po natrysku albo po pęknięciu membrany [zbiornika zrzutowego](#zbiornik-zrzutowy-pwr). W BWR para od razu skrapla się w basenie. W PWR zbiera się w powietrzu i osiada na ścianach w ok. 15 minut, dopóki są chłodniejsze: sto ton pary, czyli tyle, ile robi połowa wody z obiegu, podnosi ciśnienie o 2,7 bar. Przedział reaktora na okręcie jest przyjęty jako 2,5 raza ciaśniejszy na megawat. Liczy się wolna przestrzeń, czyli obudowa bez zbiorników, które w niej stoją, na megawat mocy reaktora (`Spec::house`, w gotowym projekcie 1). Ta sama para i ten sam wodór w dwa razy mniejszej przestrzeni podnoszą ciśnienie dwa razy bardziej. To, co przyjmuje ciepło na dole, zajmuje stałą część obudowy, więc w mniejszej jest go mniej i szybciej się grzeje. W BWR jest to woda w basenie, a w PWR beton i stal, które mają w modelu taką samą pojemność cieplną jak dawny basen. Dzięki temu szczyt ciśnienia po urwaniu rury się nie zmienił. W PWR wodór zapala się przy tym samym stężeniu, czyli w ciasnej obudowie wcześniej.
- **Pokrywa**: unosi się, gdy siła od ciśnienia pokona jej ciężar i śruby.

## Siatka rdzenia

Kształt mocy wynika z równania dyfuzji neutronów w jednej grupie. W każdej komórce neutrony mnożą się zależnie od jej reaktywności i przechodzą do sąsiednich komórek. Najwolniej gasnące rozwiązanie daje rozkład mocy, a jego wartość własna reaktywność całego rdzenia. Test porównuje ją ze wzorem dla jednorodnego rdzenia.

Większy rdzeń ma więcej komórek: od 6 do 30 kolumn i od 8 do 24 pięter, razem najwyżej 480. Gotowe projekty: reaktor basenowy 6×8, PWR 9×16, BWR 12×16, RBMK 24×18.

- **Pręty** działają tylko tam, gdzie sięgają. W dużych reaktorach co trzecia kolumna to pręty sterujące, reszta czeka wyciągnięta na SCRAM. W BWR wchodzą od dołu.
- **Para** zbiera się po drodze w górę, więc w BWR góra rdzenia ma jej najwięcej.
- **Grafitowe końcówki RBMK** wypychają wodę spod pręta i dodają reaktywności na dole. Wybuch po naciśnięciu przycisku wynika teraz z tego miejsca, a nie z umownej krzywej.
- **Ksenon** wypala się tam, gdzie moc jest duża. W RBMK moc potrafi przez to sama uciec na jedną stronę. Automat wyrównuje ją pojedynczymi prętami, a bez automatu nikt tego nie robi.
- **Wyrwany pręt** podnosi moc głównie wokół siebie. Jego waga jest zadana z góry.

## Paliwo

Kod: `src/fuel.rs`. Każda kolumna siatki ma własne wypalenie w MWd/kg. Fabryczne paliwo ma na początku mieszankę kaset w różnym wieku i niczego nie zmienia w reaktywności. Liczą się tylko różnice względem niego.

- **Wzbogacenie** ustawia się w edytorze, od 1,8% do 93%. Mocniejsze paliwo ma większy zapas reaktywności i dłużej pracuje, a w RBMK pokonuje też jamę jodową. Mniej uranu-238 to za to słabsze hamowanie po rozgrzaniu. W reaktorach bez boru rośnie też waga prętów, więc wyrwany pręt jest groźniejszy. Zbyt słabe paliwo nie utrzymuje pełnej mocy.
- **RBMK od 2,4%** dostaje dodatkowe pochłaniacze i jego para dodaje mniej mocy. Tak [zmieniono te reaktory po 1986 roku](https://world-nuclear.org/information-library/nuclear-fuel-cycle/nuclear-power-reactors/appendices/rbmk-reactors). W modelu noc z Czarnobyla kończy się wybuchem przy 2,0%, a przy 2,4% już nie.
- **Wypalanie** zabiera reaktywność tam, gdzie była moc. „Miesiąc pracy” liczy trzy kroki po dziesięć dób i za każdym razem szuka nowej równowagi mocy, pary, ksenonu, prętów i boru. Zegar wtedy stoi.
- **Wymiana** odświeża najstarszą trzecią część paliwa w kolumnie. W RBMK robi to maszyna w czasie pracy, przez pół godziny na kolumnę. Naprawdę kolumna z rysunku to kilkadziesiąt kanałów i trwałoby to wiele dni. Pozostałe reaktory trzeba wyłączyć, ostudzić i rozebrać suwnicą. Świeżego paliwa nie da się dołożyć tyle, żeby wsunięte pręty nie utrzymały zimnego rdzenia.

Przyjęte, a nie policzone z budowy kaset, są: masa uranu, wypalenie przy wyjmowaniu, tempo utraty reaktywności, zapas na początku i wpływ wzbogacenia na zapas. Czas pracy na jednym wsadzie jest więc orientacyjny. Zwykłe paliwo wystarcza w modelu na ok. 8 miesięcy w BWR, 10 w PWR i 2 w RBMK bez wymiany. Przy bardzo mocnym paliwie nadmiar zjada umowny wypalający się pochłaniacz.

## Wymiana paliwa i wypadek krytyczny

Kod: `src/hall.rs`, a miejsca z rysunku gracza układa `src/refuel.rs`. Rysunek: `src/scene_refuel.rs`. Kaseta na haku to jedna trzecia paliwa z jednej lub kilku sąsiednich kolumn siatki, a w rzeczywistości wiele kaset. Wstawienie jej do rdzenia działa tak samo jak wymiana opisana wyżej.

- **Mnożenie neutronów** (`multiply`) to największa wartość własna macierzy, która mówi, ile neutronów z jednej kasety trafia do drugiej. Pojedyncza świeża kaseta w wodzie ma 0,78, dwie obok siebie 0,94, trzy 1,016. Jedno puste miejsce osłabia sąsiedztwo ośmiokrotnie, a płyta boru trzykrotnie. Zużyte paliwo mnoży słabiej o 20%. Kaseta na haku liczy się w miarę opuszczania do stojaka.
- **Granica 0,95** pochodzi z przepisów: [10 CFR 50.68](https://www.law.cornell.edu/cfr/text/10/50.68) wymaga takiej wartości dla stojaków zalanych czystą wodą.
- **Wypadek krytyczny.** Od mnożenia równego 1 moc rośnie, a grzejąca się woda i pęcherze pary ją hamują. Dlatego po błysku moc spada i utrzymuje się, dopóki kaset nie odsunie się albo nie doleje boru. Bor zabiera 20% mnożenia. Długi wypadek rozszczelnia świeże kasety. Wzorem przebiegu jest [Tokaimura z 1999 roku](https://world-nuclear.org/information-library/safety-and-security/safety-of-plants/tokaimura-criticality-accident), gdzie reakcja trwała z przerwami 20 godzin.
- **Ciepło kaset**: około 10 kW na tonę po roku, potem maleje odwrotnie do czasu. Pojemnik przyjmuje do 4 kW na tonę. Naprawdę paliwo stoi w basenie [zwykle co najmniej 5 lat](https://www.nrc.gov/reading-rm/doc-collections/fact-sheets/dry-cask-storage).
- **Czas.** Suwnica jedzie kilkadziesiąt razy szybciej niż prawdziwa, a 12 sekund pracy suwnicy to jedna doba postoju. Elektrownia przez ten czas stoi w miejscu.

Przyjęte dla gry, a nie policzone: liczby mnożenia, sprzężenie z grzejącą się wodą, dawka w hali i liczba miejsc. Prawdziwe gęste stojaki mają płyty boru wszędzie, a w basenach PWR bor jest też w wodzie. Tutaj większość stojaka ich nie ma, żeby dało się popełnić błąd. Reaktor z kulami, CANDU i reaktor magiczny nie mają suwnicy.

**Miary.** Kaseta ma 4,4 m i jest na rysunku tak długa jak rdzeń, więc w małym reaktorze metr jest krótszy. Lustro basenu musi leżeć co najmniej 7 m nad kołnierzem zbiornika, żeby nad przenoszoną kasetą zostało 2,2 m wody. RBMK ma maszynę z osłoną, więc tego nie potrzebuje. Mnożenie liczy się w odstępach stojaka, a nie w jednostkach rysunku, więc nie zależy od wielkości reaktora.

## Koszulki i końcówki prętów

| Koszulki | Neutrony | W gorącej parze | BWR bez wody: początek topienia, wodór po 4 h |
|---|---|---|---|
| Cyrkon | punkt odniesienia | utlenia się i oddaje 6,5 MJ/kg | 84 min, ok. 3000 kg |
| Stal nierdzewna | zabiera 600 pcm więcej | tak samo szybko, ale 0,6 MJ/kg | 123 min, ok. 2900 kg |
| Węglik krzemu | jak cyrkon | 500 razy wolniej | 160 min, ok. 270 kg |

Stal [miały niektóre wczesne reaktory wodne](https://www.osti.gov/servlets/purl/1471930), na przykład [Connecticut Yankee](https://www.osti.gov/biblio/6793529). Stratę neutronów wyrównuje wtedy [wzbogacenie wyższe o ok. 1,5 punktu procentowego](https://info.ornl.gov/sites/publications/files/Pub41927.pdf); w modelu wystarcza ok. 1,2. Węglik krzemu [łapie mało neutronów i wolno się utlenia](https://pmc.ncbi.nlm.nih.gov/articles/PMC8408220/), ale jest dopiero badany.

Przyjęte dla gry: dokładna strata 600 pcm, tempo i ciepło utleniania stali, tempo dla węglika krzemu i jego cena. Model topi rdzeń zawsze przy 2800 °C. Prawdziwa stal topi się już przy ok. 1400 °C, więc jej wynik jest zbyt dobry. Resztka wodoru przy ceramice pochodzi ze stopionego rdzenia na dnie.

RBMK z prętami bez grafitowych końcówek przeżywa w modelu noc z Czarnobyla, gdy SCRAM zostanie wciśnięty: moc nie przekracza 260 MW zamiast skoczyć do kilkudziesięciu tysięcy.

## Jak mała może być obudowa

BWR zaczyna przepuszczać przy 4,1 bar (projektowe 310 kPa ponad ciśnienie powietrza), PWR przy 4,5 bar, tyle co obudowa Three Mile Island. Najwyższe ciśnienie w modelu:

| Wolna przestrzeń na megawat | BWR, urwana gruba rura | PWR, urwana główna rura bez prądu |
|---|---|---|
| 1 (gotowy projekt) | 2,8 bar | 3,4 bar |
| ok. 0,7 | 3,5 bar | 4,2 bar |
| ok. 0,55 | 4,3 bar | 5,1 bar |
| ok. 0,4 | 5,6 bar | 6,4 bar |

Stopiony rdzeń w PWR bez prądu i bez filtra rozrywa obudowę każdej wielkości, bo wodór wybucha cały naraz. Przed tym chroni filtr upustu, a nie większy budynek.

Stąd granice, od których Sprawdzenie projektu ostrzega, a miasto odmawia odbioru: 0,58 w BWR i 0,7 w gotowym PWR i CANDU (`Spec::snug`). Pilnuje ich test w `tests/siatka.rs`. W PWR o ciśnieniu decyduje ilość wody w obiegu, a nie moc, więc granica rośnie z wodą, a maleje z mocą. Dla CANDU granicy nie sprawdzono osobno.

**Szerokość zbiornika BWR.** Obok rdzenia musi zostać po metrze z każdej strony, bo tamtędy woda opada pod rdzeń (ABWR: zbiornik 7,1 m, rdzeń 5,2 m). Od tej granicy Sprawdzenie projektu ostrzega, a miasto odmawia odbioru (`Plan::pinched`). Bez niej zbiornik na 1350 MW kosztował 136 zamiast ok. 280 mln zł i z budżetu 1790 mln zł zostawało ponad 400.

Gotowy PWR z prądem dochodzi po urwaniu głównej rury do ok. 3,6 bar po półtorej minuty, a mały wyciek do 1,5–2,2 bar. Próba z pękniętą rurą ma dziurę 30 razy mniejszą, więc o wielkości obudowy decyduje Sprawdzenie projektu, a nie ona.

## Zbiornik zrzutowy PWR

Kod: `src/quench.rs` (model) i `src/scene_quench.rs` (rysunek).

Zawór stabilizatora nie wypuszcza pary wprost do obudowy, tylko do leżącego na podłodze zbiornika z chłodną wodą i azotem. Para wpada pod wodę przez dziurki w rurze i się skrapla. Zbiornik mieści jeden krótki zrzut. Gdy zawór nie zamknie się dłużej, woda się grzeje, jej poziom rośnie i ściska azot, aż pęka membrana. Od tej chwili para i woda idą do obudowy, tak jak w Three Mile Island.

| Co | W grze (blok 2772 MW) | Skąd |
|---|---|---|
| Objętość | 51 m³, w innych blokach proporcjonalnie do obiegu | 1800 stóp sześciennych, [podręcznik NRC o blokach Westinghouse](https://www.nrc.gov/docs/ML1122/ML11223A213.pdf), s. 3.2-11 i 3.2-30 |
| Woda | 75% objętości, 40 °C | tamże: zwykle trzy czwarte, najwyżej 120 °F (49 °C) |
| Azot nad wodą | 1,2 bar | tamże: 3 psi ponad ciśnienie powietrza |
| Membrana | pęka, gdy w środku jest o 6,9 bar więcej niż w obudowie | tamże: 100 psi |
| Zrzut, na który jest obliczony | 1,1 objętości pary ze stabilizatora (4,3 t): woda dochodzi do 107 °C, ciśnienie do 3,9 bar, a membrana wytrzymuje | tamże: 110% pary, najwyżej 200 °F (93 °C) i 50 psi (4,5 bar razem z ciśnieniem powietrza) |
| Chłodzenie po takim zrzucie | po godzinie 49 °C, gdy jest prąd | tamże: natrysk schładza do 120 °F (49 °C) w ok. godziny |
| Lampka gorącej wody | 46 °C (tylko w widoku 3D) | tamże: alarm przy 114 °F |

**Dlaczego nie jest osobnym elementem.** Należy do obudowy PWR i stoi tam, gdzie kończy się rura z zaworu stabilizatora. Nie ma na nim czego wybierać, a nowy element trzeba by było podłączać i opłacać. Dzięki temu dostają go też dawne projekty, bez zmiany wersji zapisu: rura, która kończyła się w wodzie na dnie, kończy się teraz w zbiorniku. Chwila zapisana w dawnej wersji wczytuje się z suchym dnem i nowym zbiornikiem.

**Układ gotowego projektu.** Rura zrzutowa schodzi między stabilizatorem a wytwornicą do zbiornika przy ścianie od strony turbiny. Droga paliwa z reaktora do basenu, po drugiej stronie, jest wolna. Zapisany gotowiec, w którym gracz niczego nie przesunął ani nie dorysował w obudowie, dostaje ten układ przy wczytaniu (`reroute` w `src/plan_water.rs`). W innych projektach rury zostają tam, gdzie poprowadził je gracz.

Uproszczenia: zbiornik nie ma własnego zaworu bezpieczeństwa, który w TMI-2 otworzył się przed membraną. Woda ma jedną temperaturę, a para skrapla się w niej cała. Po pęknięciu woda, która się nie mieści, przelewa się na podłogę, a przegrzana odparowuje w kilkanaście sekund.

## Pręty w rękach gracza i zabezpieczenia reaktora

Kod: `Plant::haul`, `Plant::block` i `Plant::control` w `src/plant.rs`. „Automat” reguluje moc, poziom i ciśnienie. „Zabezpieczenia” to osobny przełącznik: widać go po wyłączeniu automatu i na początku jest włączony. Dopiero gdy oba są wyłączone, SCRAM od przyrządów nie zadziała. Lekcje, które same każą wyłączyć automat, wyłączają od razu jedno i drugie, bo pokazują reaktor bez ochrony.

- **Waga prętów w zimnym BWR.** Zimny reaktor jest krytyczny już przy 98% wsunięcia, a następny procent drogi dodaje ponad 1000 pcm, czyli więcej niż 650 pcm neutronów opóźnionych. Pręty wyciągane równo z prędkością 5% na sekundę dawały po sekundzie moc, która topiła paliwo.
- **Tempo wyciągania.** Prawdziwe pręty wyciąga się po kolei, po kilka centymetrów na sekundę. Gra ma jeden suwak na wszystkie, więc przy mocy poniżej 15% ogranicza dodawaną reaktywność do 40 pcm/s (200 pcm/s w reaktorze szkolnym w basenie), a drogę zawsze do 1/60 na sekundę. Wsuwanie trwa 20 sekund, a SCRAM działa jak dawniej.
- **Blokada wyciągania** zatrzymuje pręty, gdy moc rośnie szybciej niż e razy w 30 sekund albo przekracza 108%.
- **SCRAM od szybkiego wzrostu mocy** działa przy wzroście szybszym niż e razy w 5 sekund, gdy prętami rusza gracz. Pozostałe progi są te same co z automatem.

Oba progi czasu, tempo prętów i próg 15% są przyjęte dla gry. Bez zabezpieczeń zimny BWR z wyciągniętymi prętami topi się po ok. 4 minutach.

## Zabezpieczenia i próby awarii

Kod: `src/backup.rs` (urządzenia) i `src/trial.rs` (próby).

- **Generator awaryjny** rusza 12 s po zaniku sieci. Zasila wtrysk i chłodzenie basenu pod reaktorem, a w PWR także małą pompę wytwornicy. Duże pompy dalej stoją.
- **Akumulatory** standardowej wielkości wystarczają na 4 godziny. Bez diesli utrzymują zawory i pompę, którą napędza para: w BWR i RBMK dolewa ona wodę do reaktora, w PWR do wytwornicy. Przestaje działać poniżej 8 bar.
- **Zbiornik pod azotem** ma 240 t wody (dla mocy 3926 MW) i ciśnienie 45 bar, które spada w miarę opróżniania. Nie potrzebuje prądu.
- **Zawory spuszczające ciśnienie** otwierają się same, gdy w BWR jest mało wody, a zbiornik pod azotem albo mocne pompy mogą ją uzupełnić. Bez tego woda nie przepchnęłaby się do reaktora. RBMK ma zawory wbudowane, jak w prawdziwych blokach, gdzie nadmiar pary uchodził do basenu pod reaktorem. Tu otwiera je tylko obsługa (przyjęte), więc próbę bez głównego wtrysku zdaje tam drugi wtrysk, a zbiornik pod azotem nie.
- **Wtrysk** to zbiornik z zimną wodą (32 °C), pompa i zawór na jednej rurze. Bez pompy albo zaworu woda nie płynie. Zawór jest potrzebny, bo w reaktorze ciśnienie jest o wiele większe niż w zbiorniku i gorąca woda cofałaby się rurą. Otwiera się razem z pompą.
- **Zapas wtrysku** wynosi 450 kg na megawat ciepła: 1250 t w PWR i 1770 t w BWR. Woda, która dopływa do reaktora, ubywa ze zbiornika. W spoczynku zapas uzupełnia stacja uzdatniania, o ile jest prąd z sieci: pusty zbiornik napełnia się dobę.
- **Woda z dna obudowy.** Gdy w zbiorniku zostanie 1% wody, pompa bierze wodę z dna obudowy, na które spływa też wyciek. [Tak samo przełącza się pompy w elektrowniach Westinghouse](https://www.nrc.gov/docs/ml1122/ML11223A220.pdf), zanim w zbiorniku zrobi się wir i pompa złapie powietrze. W BWR ostatnia jedna piąta basenu zostaje pod wylotem rury. W PWR jest na dnie tylko to, co wyciekło, i pompa bierze wodę dopiero spod ok. 36 kg na megawat (100 t, kilkanaście centymetrów na podłodze; wartość przyjęta). Kto przełączy się za wcześnie, złapie powietrze. Gdy nad nim jest mniej niż 15 kg na megawat, wydatek spada w proporcji do wody. Bez obudowy (RBMK) pompa zasysa powietrze i staje dopływ.
- **Drugi wtrysk** działa niezależnie od pierwszego i ma własny zbiornik. Obie pompy naraz nie dają więcej wody niż jedna, ale starcza jej na dwa razy dłużej.
- **Zawór zbiornika pod azotem** jest zawsze otwarty i zamyka go przycisk. Bez niego wody nie da się zatrzymać, ale zbiornik działa.
- **Filtr upustu** otwiera się przy 3,8 bar w obudowie i przepuszcza jedną tysięczną lotnych produktów rozpadu.
- **Fala** zalewa diesle i akumulatory stojące niżej niż 7,5 m nad ziemią.

Próby liczy ten sam model co zwykłą grę: brak sieci (4 h), trzęsienie ziemi i fala (10 h), pęknięta rura bez sieci (2 h), awaria głównego wtrysku (2 h) i stopiony rdzeń, do którego nikt nie dolewa wody (4 h). W czterech pierwszych rdzeń i zbiornik muszą przetrwać, a obudowa musi pozostać szczelna. W ostatniej na zewnątrz może wyjść najwyżej 0,1% jodu. Zlecenia na RBMK mają noc w Czarnobylu, opisaną niżej. Inne zlecenia mają jeszcze dwie próby: w CANDU brak sieci z zaciętymi prętami (2 h), a w HTR ucieczkę helu bez prądu (do 36 h, krócej, gdy kule już stygną). W HTR zdana próba znaczy, że żadna kula nie przekroczyła 1620 °C. Nikt nie steruje reaktorem ręcznie, działa tylko automatyka projektu.

**Noc w Czarnobylu** (`Trial::relive`). Zabezpieczenia i automat są wyłączone, a w rdzeniu przybyło ksenonu: 23 godziny na 50% i 1,5 godziny na 1% mocy. Reaktor pracuje 15 minut na 6,25% mocy, pompy obiegowe zaczynają zwalniać, a potem ktoś naciska SCRAM: na 1000 MW po 4 s, na 1500 MW po 36 s, jak naprawdę (próba zaczęła się o 1:23:04, przycisk naciśnięto o 1:23:40). Następne 3 minuty reaktor musi przetrwać. Próba jest oblana, gdy pęknie zbiornik, podniesie się pokrywa, stopi się paliwo albo moc przekroczy trzykrotność pełnej (próg przyjęty). Najwyższa moc względem pełnej:

| Poprawka | SCRAM po 4 s | SCRAM po 36 s |
| --- | --- | --- |
| żadna | ok. 33×, wybuch | ok. 37×, wybuch |
| pręty bez grafitu | 0,08× | ok. 44×, wybuch |
| paliwo 2,4% | 0,08× | 0,19× |
| obie | przetrwał | przetrwał |

Bez paliwa 2,4% moc ucieka sama już ok. 12 s po zwolnieniu pomp, dlatego przy SCRAM po 36 s pręty nie pomagają. Wynik jest ten sam dla rdzeni od 150 × 200 do 260 × 150 jednostek rysunku (test `noc_w_czarnobylu_chce_poprawek`). Prawdziwe pręty po 1986 roku zachowały grafit, ale przebudowano je tak, że pod wyciągniętym prętem nie zostaje już słup wody. Gra upraszcza to do „Bez grafitu”. Szybszego SCRAM (12 zamiast 18 s) nie ma jako osobnej poprawki.

Ceny, budżet, pojemności, wydajności i skuteczność filtra są przyjęte dla gry. Diesle nie zużywają paliwa, a woda dla wytwornicy PWR się nie kończy.

## Alarmy

Model liczy jedną listę 16 alarmów (`src/alarm.rs`), dziesięć razy na sekundę modelu. Z niej biorą i tablica na schemacie, która wisi też nad widokiem 3D (`src/app/alarms.rs`), i okienka [nastawni 3D](vr.md#nastawnia), więc zawsze pokazują to samo. SCRAM do niej nie należy, bo to stan reaktora. Alarm, który nie dotyczy danej elektrowni, się nie pojawia. Każdy gaśnie przy innej wartości, niż się zapala, żeby nie migał na granicy.

| Alarm, od najważniejszego | Zapala się | Gaśnie |
| --- | --- | --- |
| Paliwo się topi | stopiła się choć jedna komórka | po „Od nowa” |
| Rdzeń wystaje z wody | odsłonięty ponad 1% wysokości | 0,3% |
| Przegrzane paliwo | koszulka 800 °C (basen i reaktor testowy: 70% temperatury topnienia), kule 1620 °C, silnik 30 K ponad granicę | 50 stopni niżej |
| Za duża moc | 2 punkty przed SCRAM od mocy, najwyżej 112%; silnik 120% | 4 punkty niżej |
| Moc rośnie za szybko | przy tym tempie za 2 s byłoby 125% mocy; silnik: 0,4 na sekundę | 105%; silnik 0,22 |
| Brak zasilania pomp | nie ma sieci ani generatorów | wraca prąd |
| Pęknięta rura | dziura w rurze, zbiorniku albo obiegu chłodzącym; silnik: wyciek wodoru | po naprawie albo „Od nowa” |
| Mało wody w reaktorze | 86% zwykłego poziomu na czujniku, więc zepsuty czujnik myli też alarm; w obiegu pierwotnym stabilizator 10% | 90%; 15% |
| Za wysokie ciśnienie | 106%; w obiegu pierwotnym tuż przed otwarciem zaworu bezpieczeństwa, na okręcie 106% | 104%; poniżej zamknięcia zaworu |
| Za niskie ciśnienie | 86%; w obiegu pierwotnym tuż przed SCRAM od ciśnienia, a po SCRAM blisko progu wtrysku; nie w rozruchu | o 3,5–4 punkty wyżej |
| Wyciek do obudowy | 1,25 bar w obudowie | 1,15 bar |
| Pompa zasilająca stoi, Pompa obiegowa stoi | pracujące dają mniej niż 95% potrzeby; sama zapasowa może stać | gdy znów wystarcza |
| Brak prądu z sieci | odcięta sieć | wraca |
| Zła próżnia w skraplaczu | 20 kPa | 18 kPa |
| Turbina odcięta | turbina stoi poza rozruchem | rusza |

**Pierwszy alarm** to ten, od którego zaczęła się seria. Zostaje nim, aż zgasną wszystkie, choćby sam zgasł wcześniej. Gdy kilka zapala się w tej samej chwili, wygrywa ten, który zwykle powoduje pozostałe, na przykład brak prądu z sieci (`CAUSES`).

Test `w_zwyklej_pracy_nic_sie_nie_pali` pilnuje, że we wszystkich gotowych elektrowniach i w dużym BWR pełna moc, zmiany mocy i rozruch nie zapalają niczego. Po zwykłym SCRAM pali się tylko „Turbina odcięta”.

Na schemacie widać tylko palące się: na telefonie najwyżej trzy i „+N”, na komputerze sześć. Gdy na małym telefonie nie ma wolnego miejsca nawet na jeden wiersz, zostaje sama ich liczba. Dotknięcie rozwija listę ze zdaniem wyjaśnienia. Tablicy nie ma w menu, na stronach, nad stanowiskami, w hali, w zadaniu z lekcji, którego rozwiązanie zdradza, ani wtedy, gdy gracz ma wskazać rurę.

## Wyposażenie obudowy

Kod: `src/shelter.rs` (model) i `src/scene_shelter.rs` (rysunek). Cztery przyciski po zaznaczeniu obudowy: natrysk, rekombinatory, misa pod rdzeń i woda na dachu. Wszystkie ceny są przyjęte dla gry.

**Dlaczego opcje obudowy, a nie nowe elementy.** Decyzja gracza to wybór i cena, a nie miejsce na rysunku. Natrysk bierze wodę z tego samego zbiornika co wtrysk, więc nowa rura niczego by nie uczyła. Rekombinatory i misa nie mają żadnych rur, a zbiornik na dachu może stać tylko w jednym miejscu. Cztery kafelki na liście elementów i nowe błędy ustawiania nic by nie dodały, zwłaszcza na telefonie. Pole `Item::extra` jest pomijane, gdy nic nie wybrano, więc stare pliki się wczytują, a wersja zapisu zostaje 5.

| Co | Cena [mln zł] | Co daje | Wada |
|---|---|---|---|
| Natrysk | 35 | przy 1,9 bar rusza deszcz 0,16 kg/s na megawat, gaśnie przy 1,3 bar; skrapla parę i zmywa jod (e razy w 20 min) | potrzebuje prądu i zużywa zapas wtrysku, a potem wodę z dna obudowy |
| Rekombinatory | 30 | bez prądu zamieniają wodór w wodę | powolne: e razy w 45 minut; grzeją obudowę; w azocie BWR nie działają |
| Misa pod rdzeń | 60 | stop rozlewa się w 90 s, stygnie 4 razy szybciej i nie wgryza się w beton | nie ratuje rdzenia i nie obniża ciśnienia |
| Woda na dachu | 45 na 1000 MW ciepła (gotowy PWR 125) | bez prądu skrapla parę z reaktora (do 3% mocy) i chłodzi kopułę (do 2%) | kończy się, a wody, która wyciekła, nie zastąpi |

Wzory to pasywne chłodzenie AP1000, ESBWR i WWER-1200 oraz misy EPR i WWER-1200, opisane w `docs/realia.md`. Wydatek natrysku odpowiada dwóm pompom po ok. 220 kg/s. Tempo rekombinatorów, zapas wody na dachu i jej moc są przyjęte.

Dwie nowe próby liczą to, czego dawne nie sprawdzały. **16 godzin bez prądu**: diesel nie rusza. **Szczelna obudowa** (12 h): pęka rura, zacinają się zawory wtrysku, rdzeń się topi, ale diesel i woda w zbiorniku są. Na zewnątrz może wyjść najwyżej 0,002% jodu, a stop może wgryźć się w beton najwyżej na 2 cm. Filtr upustu przepuszcza ok. 0,007%, więc tu nie wystarcza.

Gotowy PWR (test `zadne_nie_zastepuje_pozostalych` w `tests/oslony.rs`), jod na zewnątrz i zagłębienie stopu w betonie:

| Wyposażenie | Rdzeń bez wody, bez prądu (próg 0,1%) | Szczelna obudowa (0,002% i 2 cm) | 16 h bez prądu |
|---|---|---|---|
| nic | wybuch wodoru, ok. 50% | 0,0027%, 15 cm | rdzeń topi się po 1,6 h |
| filtr upustu | 0,007%, zdaje | za dużo (0,007%) | nie pomaga |
| sam natrysk, same rekombinatory albo sama misa | wybuch wodoru | nie zdaje (z misą 0,0025%, 0 cm) | nie pomaga |
| woda na dachu | wybuch wodoru | 7 cm, nie zdaje | zdaje, zostaje 35% wody |
| natrysk i misa | wybuch wodoru | 0,0010%, zdaje | nie pomaga |
| dach i misa | wybuch wodoru | 0,0014%, zdaje | zdaje |
| dach, misa i rekombinatory | 0,001%, zdaje | 0,0011%, zdaje | zdaje |

Po doliczeniu drugiej doby woda na dachu się kończy, a rdzeń topi się ok. 10 godzin później. Bez misy stop, który wgryza się w beton, zapala wodór, dlatego same rekombinatory nie wystarczają.

W BWR rdzeń bez wody daje ponad 3 t wodoru, a obudowa jest ciasna, więc filtra nic tam nie zastąpi. Dlatego próby szczelnej obudowy dla BWR nie ma. CANDU przechodzi ją bez wyposażenia, bo rdzeń chłodzi woda moderatora.

W wolnym projekcie nowe próby dochodzą dopiero po wybraniu wyposażenia, a budżet rośnie wtedy o 180 mln zł. Pięć dawnych prób i zlecenia mają te same progi i ceny. Obie próby sprawdza też zlecenie dodatkowe „Uzdrowisko”.

Uproszczenia: dysze nigdy się nie zatykają, woda z natrysku nie ma dodatków wiążących jod, misa nie ma własnego chłodzenia wodą od spodu, a stop leży pod wodą tylko wtedy, gdy jest ona na dnie: w PWR potrzeba do tego 50 t, a przy mniejszej ilości działa proporcjonalnie słabiej. Woda z wężownicy wraca do reaktora sama i bez zaworów.

## Pompy, które zasysają parę

Kod: `Plant::pull`, `Plant::suction` i `Plant::ring` w `src/plant.rs`, `Plant::draw` w `src/backup.rs`. Wirnik jest zrobiony do wody. W parze i w powietrzu prawie nie podnosi ciśnienia, dlatego pompa, która je łapie, tłoczy mniej, drży i terkocze. Na rysunku i w panelu pojawia się wtedy „zasysa parę” albo „zasysa powietrze”.

- **Pompy obiegowe PWR, CANDU i okrętu.** Przepływ mnoży się przez (0,95 − α) / 0,75, ograniczone do przedziału od 0 do 1, gdzie α to udział pary w obiegu. Do 20% pary pompa radzi sobie z mieszaniną, a powyżej 95% nie tłoczy nic. Mała pompa z doświadczenia Semiscale [prawie nic nie tłoczyła przy udziale pary od 20 do 90%, a duże pompy, jak w LOFT, traciły o wiele mniej](https://www.osti.gov/servlets/purl/5444880). Przyjęta prosta leży pomiędzy nimi. Do chłodzenia odsłoniętego rdzenia wystarcza jedna piąta przepływu, więc działające pompy chronią go, dopóki pary jest mniej niż ok. 80%.
- **Pompa zasilająca** traci wydatek, gdy skraplacz jest prawie pusty: od 12 do 10% zwykłego zapasu wody spada on równo do zera. Pompa stojąca wyżej łapie parę odpowiednio wcześniej.
- **Rury basenu szkolnego** przechodzą przez ścianę nad rdzeniem. Powrót schodzi potem w wodzie prawie do dna, a u góry ma mały otwór. Gdy rura pęknie na zewnątrz, woda zejdzie najwyżej do tego otworu: wpada przez niego powietrze i ssanie ustaje. Nad rdzeniem zostaje 2,7 m wody. Tak zabezpiecza się prawdziwe reaktory basenowe. Zapisany projekt z rurą wchodzącą niżej dostaje nowe miejsce sam.
- **Pompa basenu i pompa chłodni** działają albo nie działają wcale, zależnie od tego, czy stoją pod lustrem wody.
- **Pompa wtrysku** łapie powietrze, gdy pusty jest zbiornik i brakuje wody na dnie obudowy.
- **Dmuchawa helu** tłoczy gaz, więc jej to nie dotyczy.

Granice 20 i 95% oraz próg skraplacza są przyjęte dla gry. Pompa nie psuje się od kawitacji, choć prawdziwa by się zużyła.

## Okręt podwodny

Szczegóły prawdziwych reaktorów okrętowych są tajne, ale ogólny układ i kilka liczb podano do wiadomości publicznej. Wzorem jest amerykański typ Ohio z reaktorem S8G. Sam reaktor to zwykły PWR pomniejszony do 220 MW ciepła.

Co pochodzi ze źródeł:

- **Kolejność przedziałów.** Od dziobu: sonar i torpedy, centrum dowodzenia pod kioskiem, wyrzutnie rakiet, reaktor, maszynownia, śruba. Na pierwszych amerykańskich okrętach rakietowych przedział rakiet wstawiono między centrum dowodzenia a reaktor [1]. Opis typu Ohio wymienia po kolei przedział dziobowy, rakietowy, reaktora i maszynowy [9]. Le Triomphant składa się z takich samych części, ale źródło nie podaje ich kolejności [2].
- **Sylwetka.** Okręt ma [170 m długości](https://www.navy.mil/Resources/Fact-Files/Display-FactFiles/Article/2169580/ohio-class-ssgn/) i 24 wyrzutnie [4]; na przekroju widać rząd dwunastu. Stery głębokości są na kiosku, a śruba ma siedem łopat [4].
- **Napęd.** Para z wytwornic idzie do dwóch miejsc: [główne turbiny kręcą śrubą przez przekładnię, a osobne turbogeneratory robią prąd](https://en.wikipedia.org/wiki/Nuclear_marine_propulsion). Tak pływają okręty USA, Rosji i Wielkiej Brytanii [6]. Francuski Le Triomphant ma napęd elektryczny [5], i taki mają mieć także okręty typu Columbia [3]. Na wale jest też silnik awaryjny.
- **Moc.** 220 MW ciepła [7]. Dla wału źródła podają różne liczby: [60 000 KM, czyli 45 MW](https://man.fas.org/dod-101/sys/ship/ssgn-726.htm), albo 35 000 KM, czyli 26 MW [4]. Gra przyjmuje 45 MW.
- **Paliwo.** 93% uranu-235, jak na okrętach USA [6]. Uranu-238 prawie nie ma, więc rozgrzane paliwo słabo hamuje reakcję. Hamuje ją głównie grzejąca się woda. W modelu paliwa wystarcza na około 7 lat pełnej mocy. Okręty rzadko płyną pełną mocą (średnio poniżej 30% [6]), więc to ponad 20 lat służby. Francuskie K15 pracują na uranie wzbogaconym do kilku procent [2, 6] i częściej wymieniają paliwo.
- **Bez boru.** Amerykańskie reaktory okrętowe nie mają boru w wodzie [6]. Mocą rządzą same pręty. W modelu mają duży zapas, więc reaktor rusza także kilka godzin po wyłączeniu, mimo ksenonu.
- **Obieg naturalny.** Reaktor S8G z okrętów typu Ohio oddaje znaczną część mocy bez pomp obiegowych [7]. Dokładnej liczby nie podano.
- **Osłony.** Przedział reaktora to odcinek kadłuba zamknięty grodziami z osłoną przed promieniowaniem [8]. W grze zastępuje go obudowa bezpieczeństwa. Na okrętach Ohio ma 17 m długości i 13 m średnicy [7]; tu obudowa ma 10 × 11 m.

Co jest założeniem:

- **Rozmiar.** Woda, zawory, dziury i obudowa są mniejsze w tej samej proporcji co moc, a stabilizator jest na tę skalę dwa razy większy, żeby wytrzymał szybkie zmiany mocy. Projekt musi zmieścić się w przedziale 22 × 12 m. Kadłub nie rośnie.
- **Prędkość 25 węzłów** przy pełnej mocy. Dokładna wartość jest tajna.
- **Prąd dla okrętu:** 4 MW. Generator bierze swoje pierwszy, więc przy bardzo małej mocy na śrubę prawie nic nie zostaje.
- **Uproszczony obieg.** Prawdziwy okręt ma po dwa zestawy maszyn, a tu jest po jednym. Główna turbina i jej skraplacz są narysowane osobno, ale model liczy jeden wspólny strumień pary i jeden skraplacz, a dopiero potem dzieli moc. Dlatego głównej turbiny nie da się przesunąć ani zepsuć osobno.
- **Sprawność** turbin dobrano tak, żeby z 220 MW ciepła wychodziło 45 MW na wale i 4 MW prądu.
- **Obieg naturalny** daje 25% przepływu.
- **Morze.** Woda chłodząca ma zawsze 10 °C.
- **Prędkość.** Opór rośnie z kwadratem prędkości, więc moc z sześcianem: 25 węzłów × ∛(moc na wale / 45 MW). Okręt rozpędza się i hamuje około minuty.

**Wybuch i zatonięcie.** Jeden wyrwany pręt okręt przeżywa. Gdy wylecą wszystkie naraz, moc skacze tak szybko, że paliwo rozpryskuje się w wodzie, a wybuch pary rozrywa kadłub. Tak samo zaczęła się prawdziwa awaria: w 1985 roku na [K-431](https://en.wikipedia.org/wiki/Soviet_submarine_K-431) przy wymianie paliwa pokrywa reaktora podniosła się razem z prętami. Tamten okręt stał w porcie, a ten płynie, więc do przedziału wlewa się morze, gaśnie prąd i okręt opada na dno.

**Stopienie.** Gdy pęknie rura, a wtrysk nie działa, rdzeń topi się po kilku minutach i dochodzi do 3000 °C. Po około 40 minutach przepala dno zbiornika. Wtedy zapala się wodór i rozrywa kadłub, bo przedział jest ciasny. Bez prądu, ale z całymi rurami, trwa to około 2,7 godziny, bo najpierw musi wygotować się woda. Przy małym wycieku wodoru jest za mało, żeby rozerwać kadłub: spala się, a stop sam przetapia stal. W przedziale okrętu stop zapala wodór już przy połowie stężenia z Three Mile Island, czyli około 4%. Betonu pod reaktorem nie ma, a za stalą jest morze.

Wysokie wzbogacenie samo nie grzeje stopionego paliwa. Grzeją je produkty rozszczepienia, a ich ilość zależy od mocy, z jaką reaktor pracował. Rdzeń okrętu ma jednak na tę moc mało paliwa i metalu, więc nagrzewa się szybko. W morzu bryła ma jeszcze ponad 1000 °C po 10 minutach, około 370 °C po godzinie i 230 °C po pięciu godzinach. To średnia: prawdziwa bryła byłaby w środku gorętsza, a na wierzchu chłodniejsza. Gra nie liczy jednego skutku wysokiego wzbogacenia: stopione paliwo zebrane w wodzie mogłoby samo wznowić reakcję.

**Rakiety.** Paliwo stałe ma w sobie tlen, więc woda go nie gasi. Pożar w jednej wyrzutni po 6 s przechodzi w wybuch, który zabiera sąsiednie rakiety i łamie okręt. Zapala go przycisk albo wybuch w przedziale reaktora, bo wyrzutnie są tuż za grodzią. Na [K-219](https://en.wikipedia.org/wiki/Soviet_submarine_K-219) w 1986 roku woda dostała się do wyrzutni i rakieta wybuchła, a okręt zatonął trzy dni później. Tamta rakieta miała paliwo ciekłe i wybuchła tylko ona. Przeniesienie wybuchu na sąsiednie rakiety i 6 s to założenia gry. Głowice nie dają wybuchu jądrowego.

**Prąd pod wodą.** Diesel potrzebuje powietrza, więc [pracuje dopiero wtedy, gdy okręt wysunie nad wodę maszt albo się wynurzy](https://en.wikipedia.org/wiki/Submarine_snorkel). W grze rusza na 20 m, gdy skończy się wynurzanie (0,5 m/s, bo wodę ze zbiorników balastowych wypycha sprężone powietrze, a do tego nie trzeba prądu). Do tego czasu prąd dają akumulatory. Sterują zaworami i małą pompą, którą napędza para z wytwornicy, a dużych pomp nie uciągną. W gotowym projekcie wystarczają na ok. 7 godzin (przyjęte). Bez akumulatorów i bez wynurzenia paliwo topi się po ok. 2 godzinach.

Założenia: okręt płynie na 100 m, dno jest na 300 m, a kadłub ma 5 cm stali. Stal topi się pod stopem cztery razy szybciej, niż kruszy się beton. Przepalony przedział nabiera wody w 45 s, rozerwany w 15 s, a po wybuchu rakiet w 6 s. Gra nie liczy zgniatania kadłuba przez ciśnienie.

Nie ma tsunami. Hałasu gra nie liczy, tylko o nim opowiada.

Źródła: [1] [Wikipedia: George Washington-class submarine](https://en.wikipedia.org/wiki/George_Washington-class_submarine), [2] [Wikipédia: Classe Le Triomphant](https://fr.wikipedia.org/wiki/Classe_Le_Triomphant), [3] [Wikipedia: Columbia-class submarine](https://en.wikipedia.org/wiki/Columbia-class_submarine), [4] [Wikipedia: Ohio-class submarine](https://en.wikipedia.org/wiki/Ohio-class_submarine), [5] [FAS: Triomphant](https://nuke.fas.org/guide/france/slbm/triomphant.htm), [6] [World Nuclear Association: Nuclear-Powered Ships](https://world-nuclear.org/information-library/non-power-nuclear-applications/transport/nuclear-powered-ships), [7] [Wikipedia: S8G reactor](https://en.wikipedia.org/wiki/S8G_reactor), [8] [FAS: Nuclear Propulsion](https://man.fas.org/dod-101/sys/ship/eng/reactor.html), [9] [Nuclear Companion: Ohio-Class](https://nuclearcompanion.com/data/ohio-class-ssbn-726-submarine-technical-specification/).

## RBMK na rysunku

Kod: `src/rbmk.rs` (gdzie co leży i co płynie), `src/scene_rbmk.rs` (rysunek).

**Jeden element.** Reaktor RBMK stawia się jak zbiornik w BWR: blok, rdzeń i płytę. Walczak, pompa obiegowa, kolektor, zawór bezpieczeństwa i basen pod spodem są jego częścią: przesuwają się razem z nim, kosztują razem z nim i po odwróceniu elementu przechodzą na drugą stronę. Przyjęto tak, bo model liczy cały obieg jako jedno naczynie, a osobne części trzeba by osobno wyceniać i dobierać. Dawne zapisy dostają je przy wczytaniu (`rbmk::settle`): blok zostaje na miejscu, a maszyny odsuwają się, żeby zrobić im miejsce.

**Droga wody.** Pompa tłoczy wodę przez kolektor pod blokiem do pionowych kanałów w suchym graficie. Tam woda wrze, a mieszanina idzie cienkimi rurkami przez górną płytę do walczaka. Para wychodzi z niego górą do turbiny, a woda spływa rurą w dół do pompy. Woda zasilająca wpada do walczaka, a wtrysk awaryjny do kolektora.

**Lustro wody.** Poziom z modelu (11 m) to trochę więcej niż połowa walczaka. Gdy wody ubywa, najpierw opada w walczaku, potem w rurkach nad reaktorem, a od 7,5 m odsłania paliwo w kanałach. Objętość wody jest taka jak dotąd, więc przebieg awarii się nie zmienił.

| | Na rysunku | [RBMK-1000](https://en.wikipedia.org/wiki/RBMK) |
|---|---|---|
| Walczaki | 1, w środku 2,8 × 6,5 m | 4, w środku 2,6 × 31 m |
| Pompy obiegowe | 1 | 8, zwykle pracuje 6 |
| Kanały | 6 | ponad 1660 |
| Górna płyta | 12 × 3 m, 2000 t | 17 × 3 m, ok. 2000 t |
| Grafit | 10,8 × 9,3 m | 14 × 8 m, ok. 1700 t |
| Końcówki prętów | 5,4 m grafitu, 1,5 m pod pochłaniaczem | [4,5 m grafitu, 1,25 m wody nad i pod nim](https://www-pub.iaea.org/MTCD/publications/PDF/Pub913e_web.pdf) |

**Bez kopuły.** RBMK naprawdę nie ma obudowy. Szczelne są tylko pomieszczenia na rury, a nad reaktorem jest zwykły dach hali. Basen pod blokiem przyjmuje parę z zaworów bezpieczeństwa.

**Po wybuchu.** Pierwszy wybuch unosi górną płytę i zrywa rurki, drugi rozrywa halę. Płyta spada na sztorc do szybu, a dolna zapada się o 4 m. [Tak zastano je naprawdę](https://en.wikipedia.org/wiki/RBMK): górna stoi pochylona o ok. 15 stopni od pionu. Lot płyty i chwila upadku są przyjęte.

**Moc.** Gotowy RBMK daje 1117 MW prądu, a prawdziwy 1000 MW z tej samej mocy cieplnej (3200 MW). Woda zasilająca ma w modelu 211 zamiast ok. 165 °C, a turbina jest sprawniejsza. Mocy nie zmieniono, bo rozwaliłoby to zlecenia. Przy prawdziwej sprawności rdzeń na to samo zlecenie musiałby być o ok. 12% większy: wzorcowa elektrownia na 1500 MW zdrożałaby z 2811 do 3067 i przekroczyła budżet 2980, a RBMK zbudowane już przez graczy straciłyby po ok. 10% prądu.

## Reaktor na ciężką wodę

Wzorem jest CANDU 6: [2064 MW ciepła, 728 MW prądu brutto, 380 rur z paliwem, 8,6 t/s chłodziwa, 310 °C i ok. 100 bar na wylocie, para ok. 48 bar](https://www.nuceng.ca/canteach-rev2/library/20054402.pdf). Obieg pierwotny, wytwornica i turbina działają jak w PWR, tylko bez boru.

- **Moderator.** Woda w rurach prawie nie zmienia reakcji, bo neutrony spowalnia osobny zbiornik. Część rdzenia ponad jego lustrem traci 0,35 reaktywności (przyjęte).
- **Para dodaje mocy.** Pusty rdzeń zyskuje 0,012 (przyjęte). Że wpływ jest dodatni, [potwierdza kanadyjski dozór](https://www.cnsc-ccsn.gc.ca/eng/resources/research/safety-analysis/positive-void-coefficient-of-reactivity-candus/). Moc rośnie wolniej niż w RBMK czy PWR po takim samym skoku reaktywności, bo neutron żyje tu [ok. 0,001 s](https://www-pub.iaea.org/MTCD/publications/PDF/TRS407_scr/D407_scr2.pdf).
- **Mały zapas.** Reaktor ma tylko [ok. 0,015 zapasu](https://www-pub.iaea.org/MTCD/publications/PDF/TRS407_scr/D407_scr2.pdf), więc paliwo trzeba wymieniać ciągle, bez zatrzymywania.
- **Chłodzenie moderatorem.** [Moderator odbiera ciepło także wtedy, gdy w rurach nie ma wody](https://www.nuceng.ca/canteach-rev2/library/20054402.pdf). W modelu działa to od 600 °C, gdy rury zaczynają się uginać. Jego chłodnica potrzebuje prądu.

| Pęknięta rura, wtrysk nie działa | W modelu |
|---|---|
| Moderator chłodzony | paliwo ok. 700 °C, nic się nie topi |
| Brak prądu, moderator tylko wrze | paliwo zaczyna się topić po ok. 9 h |
| Moderator wylany | paliwo topi się po ok. 10 min |

Zacięte pręty i wylewanie moderatora wzięto z awarii NRX z 12 grudnia 1952 roku. [Pręty nie wpadły do końca, moc doszła do ok. 100 MW i spadła dopiero wtedy, gdy opadł poziom ciężkiej wody](https://en.wikipedia.org/wiki/NRX). CANDU 6 nie wylewa moderatora: ma dwa niezależne systemy, pręty i wtrysk gadolinu. Wylewanie dodano do gry, żeby pokazać pierwsze reaktory. Najstarszym był [Chicago Pile-3 z 1944 roku](https://en.wikipedia.org/wiki/Chicago_Pile-3).

Reguła w Automatyce może wylać moderator sama, najwcześniej 5 s po SCRAM. Gdy znika sieć i zacinają się pręty, bez niej zbiornik pęka po ok. 75 s, a paliwo topi się po ok. 90 s. Z nią nic się nie psuje. Zapas moderatora zależy od objętości zbiornika na megawat (`Spec::pond`), więc w mniejszym szybciej się grzeje.

Przyjęte są też: 260 t moderatora w gotowcu, tempo oddawania mu ciepła, czas wylewania (30 s) i napełniania (15 min). Gra nie liczy pary, która z wrzącego moderatora trafia do obudowy, ani zbiornika osłonowego wokół reaktora, który w prawdziwym CANDU daje dodatkowy czas. Rury na rysunku są widziane od czoła, a pręty wchodzą z góry.

**Kolektory.** Duże rury obiegu nie dochodzą do zbiornika moderatora. Kończą się na [kolektorach nad reaktorem, a z nich cienkie rurki idą do każdego kanału](https://www.nuceng.ca/canteach-rev2/library/20054402.pdf). Gra rysuje po jednym kolektorze, gorący wyżej, a co druga kolumna kanałów oddaje z tej strony gorącą wodę. W prawdziwym reaktorze kolektory i rurki są po obu stronach. Pompa stoi wyżej niż paliwo. To sam rysunek: obliczenia, ceny i rozmiary są takie jak przedtem. Rdzeń na rysunku jest okrągły, bo rysują się tylko kanały, które mieszczą się w zbiorniku. Gdy ciśnienie rozrywa obieg, pęka gorący kolektor.

## Reaktor z kulami

Wzorem jest chiński HTR-PM: [250 MW ciepła, hel 250 → 750 °C, 70 bar, 96 kg/s](https://www.scipedia.com/public/Zhang_et_al_2016aa), złoże o średnicy 3 m i wysokości 11 m, para 132,5 bar. Paliwo ma 8,5% uranu-235 i jest dosypywane w czasie pracy.

Model liczy temperaturę kul na siatce rdzenia oraz grafitowy mur i ścianę zbiornika. Ciepło idzie z kuli na kulę (przewodzenie i świecenie, które szybko rośnie z temperaturą), potem przez mur i stal, a na końcu ściana świeci na chłodzony wodą szyb. Hel pod ciśnieniem dodatkowo miesza ciepło w pionie.

| Co | W modelu | Porównanie |
|---|---|---|
| Hel przy pełnej mocy | 249 → 751 °C | 250 → 750 °C |
| Staje dmuchawa, hel zostaje, pręty wsunięte | 1172 °C po 15 h | [1195 °C po 15,3 h](https://www.sciencedirect.com/science/article/abs/pii/S0306454922001323) |
| Hel uciekł, pręty wsunięte | 1467 °C po 20 h | [1449 °C po 26 h](https://www.sciencedirect.com/science/article/abs/pii/S0306454922001323), [średnio 1493 °C po 20–30 h](https://onlinelibrary.wiley.com/doi/10.1155/2020/9235783) |
| Staje wszystko, prętów nikt nie wsuwa | reakcja gaśnie po 4 min, 1212 °C po 12,5 h | – |
| Złoże szersze o 1/8, hel uciekł | 1640 °C | granica otoczek paliwa: 1620 °C |

Złoże wyższe zamiast szerszego pozostaje bezpieczne: 3,6 × 15,9 m (140 MW prądu) dochodzi bez helu do 1519 °C, a 4,5 × 10,5 m przekracza 1620 °C po 13 h. Dmuchawa i wytwornica muszą rosnąć razem z mocą złoża. Dmuchawa gotowca w tym wyższym złożu to za mało: hel wychodzi z niego o ok. 245 °C za gorący.

**Dmuchawa** (`Spec::blower`). Opór złoża liczy wzór z niemieckiej normy KTA 3102.3 z 1981 roku, zapisany m.in. w [tej pracy, wzór 9](https://arxiv.org/pdf/2203.05041): Δp/H = (320/Re + 6/Re^0,1) · (1−ε)/ε³ · G²/(2ρd), gdzie Re = G·d/(η·(1−ε)). Kule mają d = 6 cm. Szczeliny zajmują ε = 39% złoża (przyjęte), a lepkość helu to 3,674·10⁻⁷·T^0,7 Pa·s. W gotowcu wychodzi 0,84 bara. Do tego dochodzi 1,15 bara na wytwornicę i rury, dobrane tak, żeby razem było 2 bary. To liczba przyjęta: tyle podaje się dla dmuchawy HTR-PM, ale strony z tą wartością nie udało się otworzyć i sprawdzić. Przy przyjętej sprawności 80% dmuchawa bierze 3,7 MW. Stanowisko, na którym próbowano prawdziwej w pełnej skali, ma [4,5 MW](https://www.scipedia.com/public/Zhang_et_al_2016aa).

| Złoże na rysunku | Dmuchawa | Prąd po jej odjęciu | Bez helu |
|---|---|---|---|
| 3,2 × 10,9 m | 3,5 MW | 77 MW | 1394 °C |
| 3,6 × 10 m (gotowiec) | 3,7 MW | 92,5 MW | 1467 °C |
| 3,6 × 15,9 m | 13 MW | 140 MW | 1519 °C |
| 3,6 × 20 m | 28 MW | 165 MW | 1531 °C |
| 2,7 × 20 m | 16 MW | 93 MW | 1317 °C |
| 2,7 × 28 m | 54 MW | 99 MW | 1320 °C |

Prąd dmuchawy jest odjęty od mocy generatora, więc tę samą liczbę widzą zlecenia, próby, dyżur i programy. Pozostałe zużycie własne dalej jest tylko do pokazania. Gdy dmuchawa bierze ponad 7% prądu, Sprawdzenie projektu radzi obniżyć złoże i postawić drugi reaktor (próg przyjęty, w złożu o średnicy 3,6 m wypada przy ok. 14,5 m). Uproszczenia: gra nie dolicza ciepła ze sprężania helu, a wzór liczy opór w średniej temperaturze złoża. Rysunek gotowca ma 3,6 × 10 m, a obliczenia biorą za niego wymiary HTR-PM, 3 × 11 m.

Porównywane liczby to także obliczenia. W 2023 roku próbę zrobiono naprawdę: [oba reaktory, każdy przy 200 MW, wystygły bez awaryjnego chłodzenia](https://www.cell.com/joule/fulltext/S2542-4351(24)00290-3).

Przyjęte, a nie wzięte ze źródeł: masa helu (3500 kg), pojemność cieplna grafitu i stali, mieszanie ciepła w pionie, zanik ciepła po wielu godzinach i siła prętów. Przewodzenie w złożu dobrano tak, żeby wyniki były blisko powyższych obliczeń. Prądu wychodzi 92,5 MW po odjęciu dmuchawy, a w prawdziwym bloku przypada ok. 105 MW na reaktor. Para jest przegrzana: w wytwornicy woda wrze przy 332 °C, a na rurze do turbiny widać ok. 556 °C, przeliczone z ciepła pary według tablic. Prawdziwa ma 567 °C. Gra nie liczy powietrza ani wody, które mogłyby wejść do gorącego grafitu przez pękniętą rurę.

## Silnik statku kosmicznego

Wzorem jest SNRE, mały silnik jądrowy zaprojektowany w Los Alamos w 1972 roku. Nigdy go nie zbudowano, ale rdzenie tego typu pracowały na stanowiskach prób. Kod: `src/rocket.rs`, z testami.

| Wielkość przy pełnym ciągu | [SNRE](https://ntrs.nasa.gov/citations/20150023036) | Model |
|---|---|---|
| Moc cieplna | ok. 367 MW | 363 MW |
| Ciąg | ok. 16,4 tys. funtów, czyli 73 kN | 73 kN |
| Przepływ wodoru | ok. 8,5 kg/s | 8,5 kg/s |
| Impuls właściwy | ok. 875 s | 877 s |
| Gaz przed dyszą | ok. 2695 K | 2700 K |
| Ciśnienie w komorze | ok. 450 psia, czyli 31 bar | 31 bar |
| Najgorętsze paliwo | ok. 2860 K | 2920 K |

Stan pracy zgadza się dlatego, że model jest na niego nastrojony. Niezależnie wychodzi tylko bilans: strumień niesie 80–92% mocy rdzenia, a zysk prędkości zgadza się ze wzorem Ciołkowskiego do 3%.

- **Droga wodoru.** Zbiornik, zawór, turbopompa, ścianka dyszy, reflektor, turbina pompy, rdzeń, dysza. Ciepło liczy się z entalpii wodoru od 20 do 3000 K, a powyżej 1500 K także z rozpadu cząsteczek na atomy. W SNRE turbinę kręcił głównie wodór z rurek podtrzymujących rdzeń. Tu dla prostoty robi to gaz z dyszy i reflektora.
- **Ciąg.** Prędkość gazu w próżni rośnie z pierwiastkiem temperatury i zależy od tego, ile razy wylot dyszy jest szerszy od gardzieli (tu 100 razy pod względem pola). Na tarcie i rozchylenie strumienia przyjęto 7% straty.
- **Neutrony.** Kinetyka punktowa z sześcioma grupami i siedem grup ciepła powyłączeniowego. Bębny odsłaniają rdzeń od -5 do +5 dolarów. Wodór w kanałach dodaje do 1,5 dolara, więc przy nieruchomych bębnach moc sama idzie za przepływem. Rozgrzane paliwo odejmuje 1,5 pcm na stopień.
- **Paliwo** ma trzy odcinki wzdłuż osi. Pęka, gdy grzeje się szybciej niż 80 K/s, od 2950 K wyżera je wodór, a od 3100 K się topi. Zwykły skok mocy gasi samo gorące paliwo, a potem jego ubytek.
- **Wybuch** („Bębny obracają się naraz”). Wszystkie bębny obracają się do końca z prędkością 4000 stopni na sekundę. Tyle miały w próbie Kiwi-TNT w Nevadzie w 1965 roku, w której celowo zniszczono taki reaktor ([raport z Los Alamos o odłamkach paliwa](https://sgp.fas.org/othergov/doe/lanl/lib-www/la-pubs/00318050.pdf); znamy go tylko z wypisu w wyszukiwarce, bo sam plik się nie otworzył). Krok obliczeń maleje wtedy 200 razy i dalej liczy zwykła kinetyka. Reaktywność przekracza jednego dolara, więc moc rośnie na samych neutronach natychmiastowych: z pracującego silnika do ok. 110 GW, a z zimnego do ok. 2,4 TW, bo rozgrzane paliwo już hamuje reakcję, a zimne jeszcze nie. Silnik się rozlatuje, gdy paliwo jest powyżej topnienia i ogrzeje się o 400 K szybciej, niż ciepło zdąży odejść (w 0,1 s). Od naciśnięcia mija ok. 0,05 s. Rozrzucony rdzeń traci 30 dolarów i reakcja gaśnie. Zostaje 5% paliwa, które stygnie tylko przez promieniowanie, a z urwanej rury ucieka do 6 kg wodoru na sekundę, dopóki zawór jest otwarty. Wolny obrót bębnów silnika nie rozrywa.
- **Zastygły rdzeń** nie wraca do pracy. Na rysunku świeci tak, jak każe jego temperatura.
- **Ciecz w zbiorniku.** Każdy ciąg dociska wodór do rufy, tylko słaby robi to wolniej: czas maleje z pierwiastkiem przyspieszenia. Bez ciągu pływają w nim bańki pary, a przy małym zapasie krople. Ich łączne pole odpowiada temu, ile wodoru zostało.
- **Dochładzanie.** Automat trzyma przepływ, aż paliwo spadnie poniżej 600 K, i włącza go znowu powyżej 1000 K. Na to zostaje 5% zbiornika. Gdy zapas się zaczyna, silnik sam się wyłącza.
- **Rury.** Póki nie ostygną do 45–60 K, wodór w nich wrze i pompa niczego nie tłoczy. Bez pompy pod samym ciśnieniem zbiornika płynie 5% pełnego przepływu.

Przyjęte, a nie wzięte ze źródeł: pojemności cieplne i wymiana ciepła, siła bębnów i sprzężeń, tempo grzania, przy którym pęka paliwo, progi wyżerania i topnienia, przepływ bez pompy, wielkość wycieku, próg i skutki wybuchu, masa statku (18 t) i zapas wodoru (20 t). Źródło podaje dla tego rodzaju paliwa topnienie od ok. 2900 do 3050 K, zależnie od ilości uranu, więc paliwo w grze jest trochę wytrzymalsze. Gra nie liczy promieniowania przy statku ani tego, że prędkość zależy od kierunku lotu: zysk prędkości to wynik dla prostego lotu z dala od planet. Tarcza na rysunku liczy się tylko w uwagach do projektu.

Paliwa się nie wymienia (`Spec::refuels`). Cały zbiornik wodoru to ok. 40 minut pracy, a przy 367 MW ubywa w tym czasie kilkanaście gramów uranu, a w SNRE było go ok. 60 kg.

## Porównanie z podręcznikiem

Dane BWR pochodzą z podręcznika IAEA *Boiling Water Reactor Simulator with Active Safety Systems*, Training Course Series No. 23, wyd. 2.

| Wielkość | Podręcznik | Model |
|---|---|---|
| Moc cieplna | 3926 MW | 3927 MW |
| Moc elektryczna brutto | 1385 MW | 1385 MW |
| Para | 2122 kg/s | 2125 kg/s |
| Ciśnienie w skraplaczu | 11,75 kPa | 11,7 kPa |
| Turbina stop, obejście zablokowane: SCRAM | ok. 13 s | ok. 7 s |
| Ta sama próba: najwyższe ciśnienie | ok. 80,5 bar | ok. 82 bar |
| Obie pompy zasilające stop: SCRAM od poziomu | nieco ponad 2 min | ok. 55 s |

Stan pracy zgadza się dlatego, że model jest na niego nastrojony. Przebiegi awarii to prawdziwy sprawdzian i wypadają szybciej niż w podręczniku.

Ostatni wiersz odbiega najbardziej. Czas z podręcznika jest odczytany z wykresu, a tekst mówi tylko „po krótkiej chwili”. Za modelem przemawia bilans wody: między 13,5 a 11 m mieści się ok. 90 m³, a pełna moc odparowuje tyle w ok. 30 s. Do tego dochodzi wybieg pomp.

## Porównanie z Three Mile Island

PWR jest wzorowany na bloku TMI-2 (2772 MW ciepła). Dane pochodzą z [artykułu w Wikipedii](https://en.wikipedia.org/wiki/Three_Mile_Island_accident), a nie z raportu źródłowego, do którego nie udało się dotrzeć. Ilość wodoru i stopionego rdzenia pochodzi z wcześniejszych notatek projektu.

| Zdarzenie | TMI-2 | Model |
|---|---|---|
| Moc elektryczna | ok. 900 MW | 963 MW |
| SCRAM od wysokiego ciśnienia | 8 s | ok. 21 s |
| Pęka membrana zbiornika zrzutowego | 14 min 50 s ([oś czasu GPU](https://www.nrc.gov/docs/ML1924/ML19246A357.pdf)) | ok. 2 min |
| Odsłania się góra rdzenia | niedługo po 2 h | ok. 1 h 45 min |
| Ile wody uciekło | ok. 120 m³ | ok. 103 t w chwili odsłonięcia |
| Wodór | ok. 460 kg | do ok. 760 kg, jeśli nikt nie zareaguje |
| Stopiony rdzeń | co najmniej 45% | ok. 79%, jeśli nikt nie zareaguje |
| Spalenie wodoru | 9 h 50 min, skok o ok. 2 bar | ok. 3 h 2 min, wyraźnie słabsze |

Membrana pęka w grze za wcześnie. Prawdziwy zbiornik miał jeszcze własny zawór, który otworzył się po 3 min 12 s, gdy ciśnienie w środku przekroczyło otaczające o 8,3 bar (120 psi), i przez kolejne minuty odciążał membranę. W modelu tego zaworu nie ma. Skutek jest ten sam: ciśnienie w zbiorniku zdradzało otwarty zawór, ale jego wskaźnik był z tyłu pulpitu i nikt na niego nie patrzył.

Pole zaworu, objętość obiegu i chwila zatrzymania pomp są dobrane tak, żeby rdzeń odsłaniał się po około dwóch godzinach. Zgodność tego czasu nie jest więc niezależnym sprawdzianem. Potem model idzie dalej niż rzeczywistość: w TMI operatorzy zamknęli zawór i wrócili do chłodzenia, a w modelu robi to gracz.

## Porównanie z Fukushimą

Scenariusz działa na reaktorze BWR o mocy 3926 MW, a blok 1 w Fukushimie był ok. 2,5 raza mniejszy. Chronologia pochodzi z [opisu World Nuclear Association](https://world-nuclear.org/information-library/safety-and-security/safety-of-plants/fukushima-daiichi-accident). Czasy liczą się od trzęsienia ziemi. Model nie był do nich dopasowywany, poza chwilą utraty prądu.

| Zdarzenie | Blok 1 | Model, nikt nie reaguje |
|---|---|---|
| Utrata prądu | 51 min | 51 min (zadane) |
| Odsłania się góra rdzenia | ok. 3 h | ok. 1 h 50 min |
| Rdzeń się topi | ok. 4 h | ok. 2 h 15 min |
| Wybuch wodoru | ok. 25 h | ok. 3 h 10 min |
| Wodór | 800–1000 kg na blok | ok. 2100 kg po 3 h, do 3500 kg |

Wybuch przychodzi o wiele za wcześnie. W modelu wodór ucieka pod dach, gdy tylko ciśnienie w obudowie przekroczy 4,1 bar, i zapala się od razu po zebraniu ustalonej ilości.

Uratować cały rdzeń można tylko wtedy, gdy zawory otworzy się przed falą. Zrzut ciśnienia odparowuje mniej więcej jedną trzecią wody, a dolać ją szybko umieją tylko pompy zasilane z diesli. Po fali zostają wozy strażackie: do 70 kg/s bez oporu i nic powyżej 9 bar. Obie liczby są przyjęte, a nie wzięte ze źródła. Prawdziwy blok nie miał chłodni kominowej: chłodziła go woda z oceanu.

## Nagła awaria na dyżurze

Kod: `Mishap`, `Crisis` w `src/shift.rs`. Od 950 MW w co drugim dyżurze bez programu psują się naraz dwa urządzenia i komputer, który sam otwiera zawory zrzucające ciśnienie. Pomoc przychodzi po 4 godzinach. Wszystko dalej liczy model, nie ma ukrytego licznika.

| Awaria | Co jest zepsute | Naprawa razem z 3 min drogi |
|---|---|---|
| Brak sieci | diesel | BWR 18–33 min, PWR 28–53 min |
| | wtrysk | 43–93 min |
| Pęknięta rura: w BWR zasilająca (180 cm² na 3926 MW mocy cieplnej), w PWR obiegowa (30 cm²) | wtrysk | 33–113 min |
| | zawór odcinający rurę | 73–93 min |
| BWR: nie ma wody zasilającej | wtrysk | 33–113 min |
| | pompy zasilające | 73–93 min |

Czasy napraw i wielkość dziur są dobrane dla gry. Diesel w PWR naprawia się najwyżej 53 minuty, bo odkąd ciepło po wyłączeniu opada tak wolno jak naprawdę, bez prądu rdzeń odsłania się już po ok. 75 minutach. W PWR automat zatrzymuje pompę obiegową, bo rura pęka tuż przy niej. Test `trudna_awaria_wymaga_wiecej_niz_ekipy` gra 22 układy ze zleceń 950–2000 MW. Sama ekipa wysłana po minucie daje 100 punktów w 9 z nich, a w pozostałych rdzeń się topi. Kto po 10 minutach namysłu otworzy też zawory z wozami strażackimi (w PWR obejście turbiny), ma w każdym co najmniej 85 punktów nawet przy najdłuższych naprawach. W BWR bez zbiornika z azotem zawory otwarte bez prądu topią rdzeń po ok. 20–25 minutach.

Drugi wtrysk daje czas, ale nie wygrywa za gracza (`Backup::stuffy` w `src/backup.rs`). Silniki pomp obu wtrysków chłodzi jeden obieg, który stoi razem z głównym wtryskiem, a zepsuty komputer nie włącza zapasowego. Silnik drugiego wtrysku grzeje się więc od 30 °C i po 40 minutach pracy, przy 130 °C, pali się na dobre. Przy 80 °C gra ostrzega. Po naprawie głównego wtrysku chłodzenie wraca. Tak psują się także prawdziwe pompy, gdy stanie woda chłodząca albo wentylacja, ale 40 minut i liczby stopni są dobrane dla gry.

Test `brak_reakcji_nie_ratuje_dobrego_projektu` gra wzorcowe elektrownie 1350, 1600 i 2000 MW, w tym wszystkie nagłe awarie z 24 losowań dla dwóch największych. Bez reakcji rdzeń topi się w każdej, a ekipa po 5 minutach i zawory po 8 dają zawsze 100 punktów. Kto czeka z ekipą 15 minut, a z zaworami 20, przegrywa w BWR tylko pękniętą rurę.

W lekcjach awaria jest prostsza: psuje się tylko diesel albo wtrysk, a naprawa zawsze trwa 20 minut.

## Usterki na dyżurze

Kod: `src/shift.rs`. Każda narasta powoli i zmienia model, a nie tylko obraz:

- **Czujnik poziomu** zawyża do 5,8 m w ciągu 5 godzin. Regulator wody i SCRAM od poziomu znają tylko jego wskazanie, więc wody naprawdę ubywa. Dopiero przy 72% zwykłego poziomu własne czujniki zaworów wyłączają reaktor, spuszczają ciśnienie i uruchamiają wtrysk. Dyżur jest wtedy stracony, ale rdzeń zostaje cały.
- **Zawór obejścia** nie domyka się do 30% w ciągu półtorej godziny. Para omija turbinę.
- **Pompa chłodząca** (każdy reaktor) traci do 75% wydajności w ciągu 3 godzin. Psuje się próżnia, a przy dużej mocy automat odcina turbinę.

Czujnik i zawór obejścia psują się tylko w BWR. Inne reaktory mają własne usterki (`Place::list`, `plant::Flaw`). Wyniki to gotowce prowadzone za zapotrzebowaniem, z usterką od 22:00. Kto naprawi ją po godzinie albo dwóch, ma 100 punktów. Nieznaleziona usterka kosztuje 45 punktów, więc bez niej nie da się dostać progowych 60. Próżne wyprawy ekipy kosztują kolejno 10, 35, 60 punktów i tak dalej: po jednej można mieć jeszcze 90 punktów, po dwóch najwyżej 55.

| Usterka | Po czym ją widać | Nikt jej nie znalazł |
|---|---|---|
| PWR, CANDU: rurka wytwornicy, do 40% przecieku jednej całkiem pękniętej w 4 h | alarm promieniowania w parze po kwadransie, rośnie dawka, po 2 h ubywa wody w stabilizatorze | SCRAM po 3–4 h |
| PWR, CANDU: prysznic stabilizatora, w 6 h do 15 kg/s w PWR i do 22 kg/s w CANDU | w karcie stabilizatora świeci prysznic razem z grzałkami, po 3 h spada ciśnienie | SCRAM: w PWR po niecałych 4 h, w CANDU po 3–4,5 h |
| Podgrzewacz: rurka, pełny strumień po 3 h | wody w podgrzewaczu przybywa, woda do reaktora stygnie, potem drży turbina | turbina zniszczona po ok. 3,5 h |
| Turbina niskoprężna: odpływ osuszacza, do 75% w 3 h | wody w parze przybywa z 19 do 29%, ubywa prądu, potem drży turbina | turbina zniszczona po 5,5–9,5 h |
| PWR: roztwór boru, do 2 kg/s w 3 h | przybywa boru, automat go rozcieńcza i wyciąga pręty | po 3 h moc spada |
| CANDU: moderator, 3,5% na godzinę | wskaźnik moderatora opada | przy 90% automat wsuwa pręty |
| HTR: hel, 4% na godzinę | ciśnienie helu opada szybciej niż moc | SCRAM po niecałych 3 h |
| HTR: dmuchawa, do połowy przepływu w 4 h, staje po 8 h | kule coraz gorętsze przy tej samej albo mniejszej mocy | za dnia SCRAM po niecałych 4 h; w nocy, przy małej mocy, prąd zanika po 5–6 h, a SCRAM przychodzi po 8 h |

Prawdziwej rurki nie da się naprawić w czasie pracy: trzeba wyłączyć i schłodzić reaktor. W grze ekipa robi to od razu, a uciekły hel i ciężką wodę powoli dolewa.

Podgrzewacz i turbina niskoprężna mają własne usterki. W elektrowni, która je ma, przypada na nie 60% ukrytych usterek (`FRESH`). Z 24 kolejnych dób w stolicy trafia się ich 6. Zniszczona turbina kosztuje 45 punktów, a brak prądu liczy się do końca doby, choć dyżur kończy się po godzinie. Ekipa po godzinie daje 100 punktów, po trzech 99–100. Sam zamknięty zawór ratuje turbinę, ale usterka zostaje nieznaleziona, więc jest 55 punktów. Pilnuje tego test `nowe_czesci_maja_wlasne_awarie`.

Gdy w HTR ubywa helu, gra raz zwalnia czas i ostrzega, że ciśnienie zbliża się do 55 barów. Mówi o 45 minutach. Gdy wieczorem spada moc, hel dodatkowo stygnie i do SCRAM mija ok. 50 minut, a w innych godzinach więcej. Kto wyśle ekipę kwadrans później, ma 100 punktów (test `ostrzezenie_o_helu_przychodzi_na_czas`).

Gdy w HTR staje jedyna dmuchawa, po minucie reakcja gaśnie sama. Liczy się to tak samo jak SCRAM: 30 punktów mniej i koniec dyżuru po godzinie. Po naprawie stygnące kule same dodają reaktywności, dlatego automat wraca do zadanej mocy powoli: od razu do 20%, a potem o 10% na 10 minut. Bez tego moc wyskakiwała ponad granicę i był SCRAM (test `dmuchawa_w_htr`).

Przy dwóch blokach usterka zaczyna się między 19:00 a 20:30. Ekipa, która ją znajdzie, tylko jej pilnuje, więc dalej rośnie ona o połowę wolniej. Naprawa trwa 4 godziny i liczy się tylko wtedy, gdy moc cieplna bloku jest poniżej 15%. Zepsute urządzenie jest wtedy odcięte. Wyjątkiem jest wyciek helu w HTR: po znalezieniu szczeliny ekipa uzupełnia hel z butli szybciej, niż ucieka, i po kilku minutach jest go znów tyle, co trzeba. Bez tego wieczorem, gdy spada moc i hel stygnie, automat wyłączał blok i dyżur był nie do zaliczenia. Procent brakującego prądu kosztuje 8 punktów zamiast 2, bo miasto jest większe, a każdy blok to połowa jego prądu.

Tempo usterek, krzywa zapotrzebowania i punktacja są przyjęte dla gry. W prawdziwym reaktorze poziom mierzy kilka niezależnych czujników, więc jeden zepsuty nie oszukałby zabezpieczeń.

## Turbina bez obciążenia i praca na własne potrzeby

Kod: `src/island.rs`. Dopóki generator jest w sieci, obroty stoją. Gdy obciążenie znika, różnica mocy pary i prądu rozpędza wał: `d(n²)/dt = (moc pary − moc odbiorców) / (moc pełna · 5 s) − opory`. Para, która jest już w kadłubie, pracuje jeszcze ok. 0,4 s, a zawory szybkie zamykają się w 0,2 s. Przy 110% zabezpieczenie odcina turbinę, a przy 150% wirnik się rozrywa (`Ruin::Speed`), tak jak w Salem w 1991 roku. 5 s, 0,4 s i 1,2% oporów to wartości przyjęte, typowe dla dużych turbozespołów.

| Utrata sieci przy pełnej mocy | Najwyższe obroty | Zacięte zawory: rozerwanie po |
|---|---|---|
| BWR, RBMK | 104,5% | 6,4 s |
| PWR | 104,4% | 6,8 s |
| CANDU | 104,2% | 7,2 s |
| HTR | 104,9% | 6,0 s |

Prawdziwe turbiny dochodzą wtedy do ok. 103–109%. Zaciętą parę może jeszcze odciąć główny zawór. Pilnuje tego test `glowny_zawor_ratuje_turbine`.

`Plant::sever` to zanik sieci. Blok bez włączonej pracy na własne potrzeby gaśnie tak samo jak przy `blackout`. Z włączoną zostaje na wyspie: regulator obrotów daje turbinie tyle pary, ile chcą odbiorcy, automat zmniejsza moc do 60%, a reszta pary idzie obejściem (najwyżej 75% pełnego strumienia). Wszystkie gotowe reaktory z obejściem wytrzymują to przy każdej mocy od 60 do 100%, a bez obejścia SCRAM przychodzi po 5 s. Koniec wyspy to SCRAM, odcięta turbina albo obroty poniżej 94%.

Obejście nie czeka, aż ciśnienie urośnie. Regulator ciśnienia oddaje mu od razu tyle pary, ile przestała brać turbina, a zawór otwiera się w ok. 0,3 s, tak jak w dużych BWR (`Plant::relieve`). Przedtem otwierał się dopiero 1,4% powyżej zwykłego ciśnienia. W gotowym BWR to wystarczało, ale w elektrowni rozbudowanej z 515 na 1381 MW, w której urósł rdzeń, a zbiornik został, na megawat ciepła jest trzy razy mniej miejsca na parę. Ciśnienie rosło tam trzy razy szybciej, ściskało pęcherze i moc przekraczała 113% po 0,1–0,3 s, gdy obejście było jeszcze zamknięte:

| Utrata sieci w tej elektrowni | przedtem | teraz |
|---|---|---|
| przy 100% mocy | SCRAM po 0,1 s | najwyżej 108%, blok zostaje sam |
| przy 60% | skok do 120%, SCRAM po 0,3 s | najwyżej 70% |
| przy 45% | skok do 77% | najwyżej 48% |

Tak samo gasły przy pełnej mocy wzorcowe projekty na 450 i 2000 MW. Test `elektrownie_ze_zlecen_zostaja_same_przy_kazdej_mocy` gra to na wszystkich zleceniach oprócz HTR. Dalej moc zmniejszają pręty. Prawdziwy BWR szybko zwalnia też pompy obiegowe i wsuwa wybrane pręty, czego gra nie liczy.

Ciemne miasto budzi się po jednej z sześciu dzielnic. Każda chce na początku o 60% więcej prądu niż zwykle, a nadmiar maleje e razy w 150 s. Bez zapasu pary turbina zwalnia i pompy tracą prąd. Po ostatniej dzielnicy i 5 minutach blok pracuje znowu w zwykłej sieci. Wielkość nadmiaru jest przyjęta: naprawdę bywa większy, ale trwa różnie długo.

Zawory szybkie zamykają się teraz w 0,2 s, a przedtem turbina brała parę jeszcze przez 4 s po zaniku sieci. W gotowym BWR zostaje przez to ok. 4 t wody i bez prądu rdzeń odsłania się minutę później (po 3336 s zamiast 3267 s). W RBMK bez automatu wyższe ciśnienie chwilę dłużej trzyma pęcherze w ryzach: wybuch następuje po ok. 12 s zamiast 11 s.

### Burza na dyżurze

Kod: `src/storm.rs`, tablica w `src/app/storm.rs`. Zastępuje zwykłą usterkę w co trzecim dyżurze, w którym nie ma nagłej awarii ani zepsutej pompy. Nie ma jej w lekcjach, w pierwszym zleceniu, przy dwóch blokach, w HTR, z programem ani w dyżurze fabrycznym, dopóki gracz żadnego nie zaliczył. Gra mówi o niej 26–38 minut wcześniej, a próba jednego urządzenia trwa 20 minut, więc starcza czasu na jedną. Zacięte są zawory szybkie albo zawór obejścia: zawsze te, których próba była dawniej.

| Co robi gracz | Punkty |
|---|---|
| sprawdza właściwy zawór, włącza pracę na własne potrzeby, podnosi moc i budzi miasto | 100 |
| to samo, ale miasta nie budzi (po 3 godzinach robi to inna elektrownia) | 90 |
| blok gaśnie razem z siecią albo próba zostania na własnych potrzebach się nie udaje | 55 |
| nie sprawdza zaciętych zaworów szybkich: turbina się rozrywa | 10 |

Za obudzone miasto jest 10 punktów, więc odrabia ono drobne braki, a w zleceniu powiększa premię. Zgaszony blok nie zalicza dyżuru ani zlecenia: przedtem kończył dobę po godzinie i dostawał 65–80 punktów. Dyżur kończy się wtedy po 10 minutach, a gracz może go powtórzyć od zapowiedzi burzy, z tym samym zaciętym zaworem.

Od zapowiedzi burzy gra sprawdza na kopii elektrowni (150 s modelu), czy przy tej mocy blok przetrwałby utratę sieci ze sprawnymi zaworami (`Storm::foresee`). Gdy nie, tablica mówi, co zmienić, a podsumowanie podaje ten sam powód (`Why`). Zostały dwa takie projekty: zbiornik tak wąski jak rdzeń przy pełnej mocy (skok mocy) i chłodnia o połowę za mała (znika próżnia).

Od zapowiedzi do końca burzy na ekranie stoi miasto z sześcioma dzielnicami (`src/app/town.rs`): na stojącym telefonie u góry tablicy, na leżącym nad nią, na komputerze w jej prawej części, a po zgaśnięciu bloku w miejscu wykresu. Ile dzielnic świeci, mówi `Shift::awake`, liczone z tej samej wartości co okna miasta w widoku 3D. Zapalają się od lewej, zaczynając od szpitala. Świeżo przyłączona dzielnica świeci mocniej, tak jak maleje jej nadmiar poboru, a okna ciemnieją, gdy turbina zwalnia. Gdy przed burzą gracz mocno zmniejszy moc, część dzielnic też gaśnie.

To wyniki testu `burza_nagradza_przygotowanie_a_nie_szczescie`. Naprawdę zacięte zawory są bardzo rzadkie, a linie naprawia się dłużej niż pół godziny.

## Upał na dyżurze

Zwykle na dworze jest 18 °C: tak liczą się lekcje, próby, odbiór i zwykłe zlecenia. Upał trafia się na co trzecim z tych trudniejszych dyżurów, na których nie ma burzy ani nagłej awarii, obok ukrytej usterki. Najcieplej jest o 15:30 (33–38 °C), a najchłodniej o 5:00 (o 13 °C mniej). Woda z chłodni nie może być zimniejsza niż powietrze.

Gotowe projekty po dwóch i pół godziny pełnej mocy, ciśnienie w skraplaczu i prąd:

| reaktor | 18 °C | 32 °C | 38 °C | turbina odpada |
|---|---|---|---|---|
| PWR | 11,4 kPa, 961 MW | 23,3 kPa, 897 MW | 30,8 kPa, 870 MW | między 40 a 44 °C |
| BWR | 11,7 kPa, 1385 MW | 24,0 kPa, 1298 MW | 31,7 kPa, 1260 MW | między 38 a 40 °C |
| BWR z chłodnią szerszą o 30% | 8,4 kPa, 1411 MW | 17,7 kPa, 1325 MW | 23,6 kPa, 1286 MW | powyżej 44 °C |
| RBMK | 11,6 kPa, 1116 MW | 23,9 kPa, 1051 MW | 31,5 kPa, 1020 MW | między 38 a 40 °C |
| CANDU | 11,8 kPa, 686 MW | 24,1 kPa, 636 MW | 31,8 kPa, 616 MW | między 38 a 40 °C |

Podgrzewacze grzeją wodę zasilającą do temperatury pary z upustów, więc w upale dokładają do cieplejszych skroplin mniej. Przedtem do reaktora szła w upale za ciepła woda, BWR tracił przez to do 7% mocy i większa chłodnia prawie nic nie dawała.

Gotowy projekt przechodzi więc upał z małą stratą. Kłopot ma chłodnia bez zapasu, na przykład w małej elektrowni 515 MW z oceny. Doba w BWR przy 38 °C, bez usterki (test `upal_kosztuje_a_wieksza_chlodnia_pomaga`):

| chłodnia | gracz | punkty |
|---|---|---|
| gotowa, bez upału | jedzie za miastem | 100 |
| gotowa | zmniejsza moc od 28 kPa | 97 |
| o 30% szersza | zmniejsza moc od 28 kPa | 100 |
| o 20% węższa | zmniejsza moc od 28 kPa | 78 |
| o 20% węższa | jedzie za miastem do końca | 40, turbina odcięta |

Skraplacz jest w ustalonej pracy zawsze o tyle samo stopni cieplejszy od powietrza, więc gra wie już o 18:00, czy przy tej mocy turbina odpadnie po południu, i tylko wtedy ostrzega: na początku dyżuru i jeszcze raz powyżej 26 kPa, gdy zwalnia czas (test `prognoza_upalu_sie_sprawdza` porównuje to z modelem na dziesięciu projektach). Granicę 34 kPa pokazuje czerwona kreska na wykresie ciśnienia w skraplaczu. Uproszczenia: wilgotność powietrza się nie zmienia, rzeki i przepisów o jej grzaniu nie ma, a dzień jest cały czas pogodny.

## Moc BWR prowadzona przepływem

Na trudniejszych dyżurach w BWR gracz wybiera przy mocy zadanej, co steruje mocą: pręty (jak zawsze) albo przepływ. Pompy obiegowe wtedy zwalniają, w rdzeniu zostaje więcej pary, neutrony gorzej zwalniają i moc spada. Automat zmienia przepływ najwyżej o 50% na minutę i nie schodzi poniżej 45%. Niżej moc prowadzą pręty. Bez sieci, po SCRAM i przy rozruchu przepływ wraca do pełnego.

BWR z podręcznika po 10 minutach (test `przeplyw_prowadzi_moc_bwr`):

| moc | steruje | przepływ | ruch prętów | najgorętsze miejsce rdzenia | własne zużycie |
|---|---|---|---|---|---|
| 80% | pręty | 100% | 19% | 1,76× | 67,5 MW |
| 80% | przepływ | 54% | 0% | 1,60× | 59,2 MW |
| 50% | pręty | 100% | 58% | 3,91× | 67,5 MW |
| 50% | przepływ, potem pręty | 46% | 24% | 1,77× | 58,7 MW |

Przy 80% mocy zysk jest niewielki: równiejszy rdzeń i mniej prądu na pompy (przyjęte 0,25% mocy reaktora przy pełnym przepływie, dalej z sześcianem obrotów). Przy 50% jest wyraźny. Pręty wsunięte od dołu ściskają całą moc u góry rdzenia i najgorętsze paliwo ma tam 1130 °C, a z przepływem 680 °C. Przy pełnej mocy ma 1030 °C.

Sam przepływ wystarcza do ok. 75% mocy. Nie jest szybszy od prętów: do 80% schodzi w półtorej minuty, a pręty w pół. Na ksenon nie wpływa. Pary w rdzeniu jest przy 80% trochę więcej niż przy pełnej mocy (43% zamiast 41%), a gdy tę samą moc ustawią pręty, jest jej tylko 30%. Pręty, które już się wsunęły, przepływ zostawia na miejscu, więc najlepiej przełączać go przy pełnej mocy. Uczy tego lekcja „Pręty czy przepływ” (`src/lesson_flow.rs`).

Gra nie liczy niestabilności przy małym przepływie i dużej mocy, dlatego automat ma dolną granicę.

## Promieniotwórczość

W zwykłej pracy woda reaktora niesie ślad z pojedynczych nieszczelnych prętów: 0,00005% lotnych produktów rozpadu z rdzenia. Pęknięte koszulki oddają 5%, a stopione paliwo 60%. Dalej wynosi je to, co ucieka z reaktora: woda w całości, para dziesięć razy słabiej, dopóki rdzeń jest pod wodą. Basen pod reaktorem BWR przepuszcza 2%.

Cała obudowa prawie nic nie oddaje. Oddaje ją upust gazu, dziura po wybuchu wodoru, rura pęknięta poza obudową, pęknięta rurka wytwornicy PWR albo brak obudowy. Alarm włącza się powyżej 50 µSv/h w obudowie i 1 µSv/h na zewnątrz, a w PWR także wtedy, gdy skażona jest para w wytwornicy.

Panel „Dawka na zewnątrz” przelicza te ułamki na jod-131, bo nim zwykle porównuje się awarie. Rdzeń ma go 1 PBq na megawat mocy cieplnej, tak jak w Czarnobylu: [3200 PBq, z czego uciekło ok. 1760 PBq](https://www.oecd-nea.org/rp/chernobyl/c02). Dla Fukushimy przyjęto [160 PBq z trzech bloków](https://world-nuclear.org/information-library/safety-and-security/safety-of-plants/appendices/fukushima-radiation-exposure), choć szacunki sięgają od 130 do 500 PBq. Dla Three Mile Island [ok. 15 kiurów](https://www.nrc.gov/docs/ML2009/ML20096A529.pdf), czyli 0,55 TBq.

Woda rozlana poza obudową zatrzymuje 90% jodu, a reszta uchodzi z parą. To przyjęta wartość. Miernik dawki nie odróżnia kałuży od chmury.

Te ułamki, progi i przeliczenie na dawkę są przyjęte, tylko co do rzędu wielkości. Nie ma pogody, zaniku jodu z czasem ani odległości innej niż ogrodzenie.

## Budowa bloków BWR i PWR

Kod: `src/plan_water.rs` (rury) i `src/scene_dry.rs` (rysunek).

- **Obejście turbiny** odchodzi za głównym zaworem na parze. Zamknięty zawór odcina więc turbinę i skraplacz naraz, a parę wypuszczają zawory bezpieczeństwa. Stare rysunki z obejściem przed zaworem działają po staremu i mają podpowiedź.
- **Stabilizator PWR** łączy się z gorącą rurą, a nie ze zbiornikiem.
- **Króćce wody** w BWR i PWR leżą na 45% wysokości zbiornika, licząc od góry, czyli nad paliwem. Pęknięta rura w BWR wypuszcza wodę do 70% zwykłego poziomu (ok. 9,5 m, a paliwo sięga 8,5 m), dalej ucieka już tylko para. Inne reaktory mają króćce na 62%. W starych zapisach poziomy odcinek rury przy zbiorniku przesuwa się w górę razem z armaturą.
- **Zawór bezpieczeństwa** stojący poza obudową daje ostrzeżenie.
- **Drugi wtrysk** we wzorcach zleceń ma własną rurę do króćca z drugiej strony zbiornika.
- **Moc generatora** to moc brutto. Obok jest napisane, ile zużywa sama elektrownia: przyjęte 5% pełnej mocy. Zlecenia i dyżury liczą moc brutto.
- **Zwykła turbina** ma sprawność prawdziwej, która osusza parę między stopniami. Rysunek tego osuszacza nie pokazuje.
- **Tylko na rysunku**: separatory i osuszacz nad rdzeniem BWR (te same, które wyjmuje się przy wymianie paliwa), strop z rurami nad wodą w obudowie, drugi agregat w budynku diesli i przerwy na skrzyżowaniach rur.
- Obejście przymyka się stopniowo, gdy ciśnienie w skraplaczu rośnie od 58 do 60 kPa.

## Uproszczenia

- Pompy obiegowe TMI-2 zatrzymywano parami. W scenariuszu stają wszystkie naraz po 100 minutach.
- Póki zawór stabilizatora jest otwarty, a w obiegu jest para, wskaźnik poziomu idzie do 100%. To przyjęta reguła, a nie wynik obliczeń przepływu.
- Wodór w obudowie PWR zapala się raz i podnosi ciśnienie tym bardziej, im więcej się go zebrało. Przy prądzie iskra zapala go wcześnie, przy stężeniu z Three Mile Island (276 kg w gotowym projekcie, +1,9 bar), i gotowa obudowa to wytrzymuje. Bez prądu gra zakłada, że iskry nie ma: wodór zapala dopiero stop, który wypadł ze zbiornika, albo stężenie 2,2 raza większe. Ciśnienie przekracza wtedy 4,5 bar i obudowa pęka. To uproszczenie na niekorzyść PWR: prawdziwe duże obudowy pękają zwykle dopiero przy ciśnieniu ok. dwa razy wyższym od projektowego. Filtr upustu w PWR otwiera się także od samego wodoru, zanim zbierze się go niebezpiecznie dużo. Gdy nie ma prądu, wypuszczony wodór zbiera się w hali nad obudową i tam wybucha, a obudowa z rdzeniem zostaje cała. To przybliżenie Fukushimy: w bloku 4 wybuchł wodór, który przyszedł rurami upustu z bloku 3.

- W samouczku „Warsztat: rdzeń” ucieczka neutronów z RBMK wychodzi za duża (ok. 7%, a w BWR 2,4%). Prawdziwy RBMK jest większy, więc powinno z niego uciekać mniej.
- Mała elektrownia wojskowa jest wzorowana na SL-1: [3 MW ciepła, 200 kW prądu i 400 kW ogrzewania dla bazy](https://en.wikipedia.org/wiki/SL-1). W grze daje ok. 270 kW prądu. Sprawność turbiny dobrano do tego wyniku. Gra nie rysuje ogrzewania budynków: całe ciepło, którego turbina nie zamieni w prąd, zabiera skraplacz.
- RBMK, reaktor szkolny i mała elektrownia wojskowa mają parametry dobrane tak, żeby przebieg przypominał znane zdarzenia. Nie są sprawdzone z danymi krok po kroku.
- RBMK na rysunku ma jeden walczak, jedną pompę i kilka kanałów, a prawdziwy cztery walczaki, osiem pomp i ponad 1660 kanałów. Szczegóły: [RBMK na rysunku](#rbmk-na-rysunku).
- Stan reaktora przed wybuchem w Czarnobylu jest zadany z góry: mała moc, wyciągnięte pręty, słabnące pompy. Ilość ksenonu wynika z historii tej doby (połowa mocy, potem spadek prawie do zera), ale resztę reaktywności dobiera się tak, żeby reaktor był krytyczny przy wyciągniętych prętach. Bez wciśnięcia SCRAM ten reaktor w modelu też wybucha, po kilkunastu sekundach.
- Drugi wybuch w Czarnobylu jest tylko na obrazie: następuje 1,6 sekundy po zerwaniu pokrywy, rozrywa rdzeń i halę i rozrzuca grafit z paliwem. Świadkowie mówili o dwóch wybuchach w odstępie kilku sekund, a przyczyna drugiego jest sporna, więc model jej nie liczy. Liczba i lot kawałków są przyjęte, a dawka nie dolicza paliwa leżącego wokół bloku.
- Waga ksenonu i tempo jego wypalania są przyjęte dla typowego strumienia neutronów, nie obliczone z budowy rdzenia. Zapas prętów też jest przyjęty, a to on decyduje, czy reaktor wpadnie w jamę jodową. W modelu wpada w nią RBMK, a BWR nie.
- Automat RBMK nie wysuwa prętów dalej niż do 20% wsunięcia. To umowny odpowiednik wymaganego zapasu prętów.
- Automat BWR zatrzymuje pręty przy 22% wsunięcia. W modelu wyciągnięte dalej zabierają moc: przesuwa się ona na dół rdzenia, woda wrze niżej, a para hamuje reakcję. Po nocy na 30% reaktor ma od razu ok. 92% mocy, a całą po ok. 4 godzinach, gdy ubędzie ksenonu. Prawdziwy BWR reguluje moc także przepływem wody, czego gra nie liczy.
- Zbyt szybkie grzanie tylko wywołuje ostrzeżenie. Naprężenia w ścianie nie są liczone.
- Automat zawsze utrzymuje 55 °C/h, a źródło neutronów jest stałe.
- Siatka jest płaska: nie widać, co dzieje się w głąb rysunku. Jedna komórka zastępuje wiele kaset.
- Kształt mocy ustala się w ułamku sekundy i nie czeka na neutrony opóźnione. Przy bardzo szybkich skokach to przybliżenie.
- Droga neutronu, waga prętów i siła grafitowych końcówek to wartości przyjęte, a nie policzone z budowy kaset. Rozłożenie paliwa jest dobrane tak, żeby przy wyjętych prętach moc była w miarę równa.
- Woda płynie w każdej kolumnie tak samo i nie miesza się między kolumnami.
- Woda z wtrysku ma zawsze 2500 ppm boru. Bor nie osadza się na paliwie.
- Zawór bezpieczeństwa wypycha nadmiar wody, gdy obieg pierwotny wypełni się po brzegi.
- Kierunek wody w skraplaczu nic nie zmienia, bo para skrapla się w stałej temperaturze. W wymienniku woda–woda przepływ od góry obniża wymianę o jedną czwartą. To przyjęta wartość.
- Długość i średnica rur nie wpływają na opór.
- Pompa zasilająca jest liczona względem turbiny, a nie rdzenia: do większej turbiny sama daje więcej wody.
- Woda w obiegu PWR ma jedną średnią temperaturę. Awaria przychodzi więc dopiero, gdy ta średnia dojdzie do wrzenia (342 °C). W prawdziwym PWR woda najpierw zawrzałaby u góry rdzenia, więc zapas na większy rdzeń byłby mniejszy.
- Uwagi z równowagi nie obejmują reaktora z kulami, który ma własne progi, ani reguł automatu ustawionych przez gracza. Projekt o włos od granicy wydajności pompy zasilającej (ok. 2%) może się zachować inaczej, niż mówi uwaga.
- Cząstki pary, wody i ognia są tylko obrazem. Ruch wody i pary liczy osobna symulacja (`src/fluid.rs`), która dostaje z modelu poziomy, temperatury i przepływy (`src/flow.rs`), ale niczego do niego nie oddaje.
- Pompa działa, gdy stoi pod lustrem wody, a powyżej niego nie ciągnie wcale. Prawdziwa pompa potrafi podnieść wodę o kilka metrów, o ile jest zalana, ale gorąca woda w skraplaczu zaczęłaby wtedy wrzeć. Gdy pompy stoją jedna za drugą, liczy się tylko pierwsza.
