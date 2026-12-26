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
- **Stabilizator ręcznie**: w PWR grzałki 1,8 MW, prysznic 30 kg/s, dopływ i upust po 12 kg/s, w innych reaktorach w proporcji do mocy. Bez prądu nie działają. Liczby są przyjęte tak, żeby skutek było widać w kilka minut.
- **Kran nad czajnikiem**: pełny czajnik w 15 s, a nadmiar się przelewa.
- **Jod i ksenon**: jod-135 rozpada się w ksenon-135, a ten pochłania neutrony, aż się wypali albo rozpadnie. Szczyt wypada 7–11 godzin po wyłączeniu.
- **Rozruch**: reaktor od poziomu źródła neutronów, grzanie najwyżej 55 °C/h, upust puchnącej wody, rozpędzanie turbiny przez 10 minut i synchronizacja z siecią.
- **Ciepło powyłączeniowe**: cztery składniki o różnym czasie zaniku.
- **Turbina**: przepływ zależny od różnicy ciśnień, rozprężanie izentropowe i sprawność 0,862.
- **Chłodzenie**: skraplacz, obieg wody i chłodnia, z bezwładnością cieplną. W reaktorze basenowym obieg basenu i obieg chłodni to dwa osobne przepływy, każdy z własną pompą.
- **Promieniotwórczość poza paliwem**: ułamek lotnych produktów rozpadu, który wyszedł z paliwa, i jego droga: woda reaktora, obudowa, powietrze na zewnątrz. Mierniki stoją w obudowie i przy ogrodzeniu, a nie w rdzeniu.
- **Wyciek**: przepływ zależy od pola dziury i ciśnienia. Zawór między reaktorem a dziurą go zatrzymuje.
- **Odsłonięty rdzeń**: piętra nad wodą nagrzewają się, koszulki utleniają się w parze i powstaje wodór. Każda komórka topi się osobno. Przegrzane paliwo po zalaniu stygnie powoli, bo oddziela je warstwa pary. Gdy dość wodoru ucieknie z obudowy, wybucha.
- **Suchy zbiornik**: para bez wody grzeje się ponad temperaturę wrzenia. Jej ciśnienie i ciepło właściwe dobrano do tablic parowych przy 10-150 bar, więc wyschnięcie nie daje skoku ciśnienia. Zawór wypuszcza parę tak gorącą, jaka jest w obiegu.
- **Obudowa bezpieczeństwa**: ciśnienie to powietrze, para nad wodą na dnie oraz para i wodór z awarii. W BWR para od razu skrapla się w basenie. W PWR zbiera się w powietrzu i osiada na ścianach w ok. 15 minut, dopóki są chłodniejsze: sto ton pary, czyli tyle, ile robi połowa wody z obiegu, podnosi ciśnienie o 2,7 bar. Przedział reaktora na okręcie jest przyjęty jako 2,5 raza ciaśniejszy na megawat. Liczy się wolna przestrzeń, czyli obudowa bez zbiorników, które w niej stoją, na megawat mocy reaktora (`Spec::house`, w gotowym projekcie 1). Ta sama para i ten sam wodór w dwa razy mniejszej przestrzeni podnoszą ciśnienie dwa razy bardziej. Woda na dnie zajmuje stałą część obudowy, więc w mniejszej jest jej mniej i szybciej się grzeje. W PWR wodór zapala się przy tym samym stężeniu, czyli w ciasnej obudowie wcześniej.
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
- **Wymiana** odświeża najstarszą trzecią część paliwa w kolumnie. W RBMK robi to maszyna w czasie pracy, przez pół godziny na kolumnę. Naprawdę kolumna z rysunku to kilkadziesiąt kanałów i trwałoby to wiele dni. Pozostałe reaktory trzeba wyłączyć, ostudzić i rozebrać w hali paliwa. Świeżego paliwa nie da się dołożyć tyle, żeby wsunięte pręty nie utrzymały zimnego rdzenia.

Przyjęte, a nie policzone z budowy kaset, są: masa uranu, wypalenie przy wyjmowaniu, tempo utraty reaktywności, zapas na początku i wpływ wzbogacenia na zapas. Czas pracy na jednym wsadzie jest więc orientacyjny. Zwykłe paliwo wystarcza w modelu na ok. 8 miesięcy w BWR, 10 w PWR i 2 w RBMK bez wymiany. Przy bardzo mocnym paliwie nadmiar zjada umowny wypalający się pochłaniacz.

## Hala paliwa i wypadek krytyczny

Kod: `src/hall.rs`, rysunek: `src/app/hall.rs`. Kaseta w hali to jedna trzecia paliwa z jednej lub kilku sąsiednich kolumn siatki, a w rzeczywistości wiele kaset. Wstawienie jej do rdzenia działa tak samo jak wymiana opisana wyżej.

- **Mnożenie neutronów** (`multiply`) to największa wartość własna macierzy, która mówi, ile neutronów z jednej kasety trafia do drugiej. Pojedyncza świeża kaseta w wodzie ma 0,78, dwie obok siebie 0,94, trzy 1,016. Jedno puste miejsce osłabia sąsiedztwo ośmiokrotnie, a płyta boru trzykrotnie. Zużyte paliwo mnoży słabiej o 20%. Kaseta na haku liczy się w miarę opuszczania do stojaka.
- **Granica 0,95** pochodzi z przepisów: [10 CFR 50.68](https://www.law.cornell.edu/cfr/text/10/50.68) wymaga takiej wartości dla stojaków zalanych czystą wodą.
- **Wypadek krytyczny.** Od mnożenia równego 1 moc rośnie, a grzejąca się woda i pęcherze pary ją hamują. Dlatego po błysku moc spada i utrzymuje się, dopóki kaset nie odsunie się albo nie doleje boru. Bor zabiera 20% mnożenia. Długi wypadek rozszczelnia świeże kasety. Wzorem przebiegu jest [Tokaimura z 1999 roku](https://world-nuclear.org/information-library/safety-and-security/safety-of-plants/tokaimura-criticality-accident), gdzie reakcja trwała z przerwami 20 godzin.
- **Ciepło kaset**: około 10 kW na tonę po roku, potem maleje odwrotnie do czasu. Pojemnik przyjmuje do 4 kW na tonę. Naprawdę paliwo stoi w basenie [zwykle co najmniej 5 lat](https://www.nrc.gov/reading-rm/doc-collections/fact-sheets/dry-cask-storage).
- **Czas.** Suwnica jedzie kilkadziesiąt razy szybciej niż prawdziwa, a 12 sekund w hali to jedna doba postoju. Elektrownia przez ten czas stoi w miejscu.

Przyjęte dla gry, a nie policzone: liczby mnożenia, sprzężenie z grzejącą się wodą, dawka w hali i liczba miejsc. Prawdziwe gęste stojaki mają płyty boru wszędzie, a w basenach PWR bor jest też w wodzie. Tutaj większość stojaka ich nie ma, żeby dało się popełnić błąd. Reaktor z kulami, CANDU i reaktor magiczny nie mają hali.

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

BWR zaczyna przepuszczać przy 4,1 bar (projektowe 310 kPa ponad ciśnienie powietrza), PWR przy 4,5 bar, tyle co [obudowa Three Mile Island](elektrownia.md). Najwyższe ciśnienie w modelu:

| Wolna przestrzeń na megawat | BWR, urwana gruba rura | PWR, urwana główna rura bez prądu | PWR, stopiony rdzeń i nikt nie dolewa wody |
|---|---|---|---|
| 1 (gotowy projekt) | 2,8 bar | 3,4 bar | 3,9 bar |
| ok. 0,7 | 3,5 bar | 4,2 bar | 4,4 bar |
| ok. 0,55 | 4,3 bar | 5,1 bar | mniej niż z urwanej rury |
| ok. 0,4 | 5,6 bar | 6,4 bar | mniej niż z urwanej rury |

Stąd granice, od których Sprawdzenie projektu ostrzega, a miasto odmawia odbioru: 0,58 w BWR i 0,7 w gotowym PWR i CANDU (`Spec::snug`). Pilnuje ich test w `tests/siatka.rs`. W PWR o ciśnieniu decyduje ilość wody w obiegu, a nie moc, więc granica rośnie z wodą, a maleje z mocą. Dla CANDU granicy nie sprawdzono osobno.

Gotowy PWR z prądem dochodzi po urwaniu głównej rury do ok. 3,6 bar po półtorej minuty, a mały wyciek do 1,5–2,2 bar. Próba z pękniętą rurą ma dziurę 30 razy mniejszą, więc o wielkości obudowy decyduje Sprawdzenie projektu, a nie ona.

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
- **Zawory spuszczające ciśnienie** otwierają się same, gdy w BWR jest mało wody, a zbiornik pod azotem albo mocne pompy mogą ją uzupełnić. Bez tego woda nie przepchnęłaby się do reaktora.
- **Wtrysk** to zbiornik z zimną wodą (32 °C), pompa i zawór na jednej rurze. Bez pompy albo zaworu woda nie płynie. Zawór jest potrzebny, bo w reaktorze ciśnienie jest o wiele większe niż w zbiorniku i gorąca woda cofałaby się rurą. Otwiera się razem z pompą.
- **Zapas wtrysku** wynosi 450 kg na megawat ciepła: 1250 t w PWR i 1770 t w BWR. Woda, która dopływa do reaktora, ubywa ze zbiornika. W spoczynku zapas uzupełnia stacja uzdatniania, o ile jest prąd z sieci: pusty zbiornik napełnia się dobę.
- **Woda z dna obudowy.** Gdy w zbiorniku zostanie 1% wody, pompa bierze wodę z basenu na dnie obudowy, do którego spływa też wyciek. [Tak samo przełącza się pompy w elektrowniach Westinghouse](https://www.nrc.gov/docs/ml1122/ML11223A220.pdf), zanim w zbiorniku zrobi się wir i pompa złapie powietrze. Ostatnia jedna piąta basenu zostaje pod wylotem rury. Gdy nad nim jest mniej niż 15 kg na megawat, wydatek spada w proporcji do wody. Bez obudowy (RBMK) pompa zasysa powietrze i staje dopływ. Woda w basenie jest od początku, także w PWR, gdzie prawdziwe bloki mają zwykle suchą podłogę.
- **Drugi wtrysk** działa niezależnie od pierwszego i ma własny zbiornik. Obie pompy naraz nie dają więcej wody niż jedna, ale starcza jej na dwa razy dłużej.
- **Zawór zbiornika pod azotem** jest zawsze otwarty i zamyka go przycisk. Bez niego wody nie da się zatrzymać, ale zbiornik działa.
- **Filtr upustu** otwiera się przy 3,8 bar w obudowie i przepuszcza jedną tysięczną lotnych produktów rozpadu.
- **Fala** zalewa diesle i akumulatory stojące niżej niż 7,5 m nad ziemią.

Próby liczy ten sam model co zwykłą grę: brak sieci (4 h), trzęsienie ziemi i fala (10 h), pęknięta rura bez sieci (2 h), awaria głównego wtrysku (2 h) i stopiony rdzeń, do którego nikt nie dolewa wody (4 h). W czterech pierwszych rdzeń i zbiornik muszą przetrwać, a obudowa musi pozostać szczelna. W ostatniej na zewnątrz może wyjść najwyżej 0,1% jodu. Zlecenia mają jeszcze dwie próby: w CANDU brak sieci z zaciętymi prętami (2 h), a w HTR ucieczkę helu bez prądu (do 36 h, krócej, gdy kule już stygną). W HTR zdana próba znaczy, że żadna kula nie przekroczyła 1620 °C. Nikt nie steruje reaktorem ręcznie, działa tylko automatyka projektu.

Ceny, budżet, pojemności, wydajności i skuteczność filtra są przyjęte dla gry. Diesle nie zużywają paliwa, a woda dla wytwornicy PWR się nie kończy.

## Pompy, które zasysają parę

Kod: `Plant::pull`, `Plant::suction` i `Plant::ring` w `src/plant.rs`, `Plant::draw` w `src/backup.rs`. Wirnik jest zrobiony do wody. W parze i w powietrzu prawie nie podnosi ciśnienia, dlatego pompa, która je łapie, tłoczy mniej, drży i terkocze. Na rysunku i w panelu pojawia się wtedy „zasysa parę” albo „zasysa powietrze”.

- **Pompy obiegowe PWR, CANDU i okrętu.** Przepływ mnoży się przez (0,95 − α) / 0,75, ograniczone do przedziału od 0 do 1, gdzie α to udział pary w obiegu. Do 20% pary pompa radzi sobie z mieszaniną, a powyżej 95% nie tłoczy nic. Mała pompa z doświadczenia Semiscale [prawie nic nie tłoczyła przy udziale pary od 20 do 90%, a duże pompy, jak w LOFT, traciły o wiele mniej](https://www.osti.gov/servlets/purl/5444880). Przyjęta prosta leży pomiędzy nimi. Do chłodzenia odsłoniętego rdzenia wystarcza jedna piąta przepływu, więc działające pompy chronią go, dopóki pary jest mniej niż ok. 80%.
- **Pompa zasilająca** traci wydatek, gdy skraplacz jest prawie pusty: od 12 do 10% zwykłego zapasu wody spada on równo do zera. Pompa stojąca wyżej łapie parę odpowiednio wcześniej.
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

Nie ma prób awarii ani tsunami. Hałasu gra nie liczy, tylko o nim opowiada.

Źródła: [1] [Wikipedia: George Washington-class submarine](https://en.wikipedia.org/wiki/George_Washington-class_submarine), [2] [Wikipédia: Classe Le Triomphant](https://fr.wikipedia.org/wiki/Classe_Le_Triomphant), [3] [Wikipedia: Columbia-class submarine](https://en.wikipedia.org/wiki/Columbia-class_submarine), [4] [Wikipedia: Ohio-class submarine](https://en.wikipedia.org/wiki/Ohio-class_submarine), [5] [FAS: Triomphant](https://nuke.fas.org/guide/france/slbm/triomphant.htm), [6] [World Nuclear Association: Nuclear-Powered Ships](https://world-nuclear.org/information-library/non-power-nuclear-applications/transport/nuclear-powered-ships), [7] [Wikipedia: S8G reactor](https://en.wikipedia.org/wiki/S8G_reactor), [8] [FAS: Nuclear Propulsion](https://man.fas.org/dod-101/sys/ship/eng/reactor.html), [9] [Nuclear Companion: Ohio-Class](https://nuclearcompanion.com/data/ohio-class-ssbn-726-submarine-technical-specification/).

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

Złoże wyższe zamiast szerszego pozostaje bezpieczne: 4 × 17,5 m (153 MW prądu) dochodzi bez helu do 1519 °C, a 5 × 11,5 m (157 MW) przekracza 1620 °C po 13 h. Dmuchawa i wytwornica muszą rosnąć razem z mocą złoża. Dmuchawa gotowca w tym wyższym złożu to za mało: hel wychodzi z niego o ok. 245 °C za gorący.

Porównywane liczby to także obliczenia. W 2023 roku próbę zrobiono naprawdę: [oba reaktory, każdy przy 200 MW, wystygły bez awaryjnego chłodzenia](https://www.cell.com/joule/fulltext/S2542-4351(24)00290-3).

Przyjęte, a nie wzięte ze źródeł: masa helu (3500 kg), pojemność cieplna grafitu i stali, mieszanie ciepła w pionie, zanik ciepła po wielu godzinach i siła prętów. Przewodzenie w złożu dobrano tak, żeby wyniki były blisko powyższych obliczeń. Prądu wychodzi 96 MW, a w prawdziwym bloku przypada ok. 105 MW na reaktor. Gra nie liczy powietrza ani wody, które mogłyby wejść do gorącego grafitu przez pękniętą rurę.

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
- **Paliwo** ma trzy odcinki wzdłuż osi. Pęka, gdy grzeje się szybciej niż 80 K/s, od 2950 K wyżera je wodór, a od 3100 K się topi. Reaktor nie wybucha jak bomba: nawet przy skoku mocy gasi go gorące paliwo, a potem jego ubytek.
- **Dochładzanie.** Automat trzyma przepływ, aż paliwo spadnie poniżej 600 K, i włącza go znowu powyżej 1000 K. Na to zostaje 5% zbiornika. Gdy zapas się zaczyna, silnik sam się wyłącza.
- **Rury.** Póki nie ostygną do 45–60 K, wodór w nich wrze i pompa niczego nie tłoczy. Bez pompy pod samym ciśnieniem zbiornika płynie 5% pełnego przepływu.

Przyjęte, a nie wzięte ze źródeł: pojemności cieplne i wymiana ciepła, siła bębnów i sprzężeń, tempo grzania, przy którym pęka paliwo, progi wyżerania i topnienia, przepływ bez pompy, wielkość wycieku, masa statku (18 t) i zapas wodoru (20 t). Źródło podaje dla tego rodzaju paliwa topnienie od ok. 2900 do 3050 K, zależnie od ilości uranu, więc paliwo w grze jest trochę wytrzymalsze. Gra nie liczy promieniowania przy statku ani tego, że prędkość zależy od kierunku lotu: zysk prędkości to wynik dla prostego lotu z dala od planet. Tarcza na rysunku liczy się tylko w uwagach do projektu.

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
| Odsłania się góra rdzenia | niedługo po 2 h | ok. 1 h 45 min |
| Ile wody uciekło | ok. 120 m³ | ok. 103 t w chwili odsłonięcia |
| Wodór | ok. 460 kg | do ok. 760 kg, jeśli nikt nie zareaguje |
| Stopiony rdzeń | co najmniej 45% | ok. 79%, jeśli nikt nie zareaguje |
| Spalenie wodoru | 9 h 50 min, skok o ok. 2 bar | ok. 3 h 2 min, wyraźnie słabsze |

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

## Usterki na dyżurze

Kod: `src/shift.rs`. Każda narasta powoli i zmienia model, a nie tylko obraz:

- **Czujnik poziomu** zawyża do 5,8 m w ciągu 5 godzin. Regulator wody i zabezpieczenia znają tylko jego wskazanie, więc wody naprawdę ubywa i nic nie wyłącza reaktora.
- **Zawór obejścia** nie domyka się do 30% w ciągu półtorej godziny. Para omija turbinę.
- **Pompa chłodząca** (każdy reaktor) traci do 75% wydajności w ciągu 3 godzin. Psuje się próżnia, a przy dużej mocy automat odcina turbinę.

Czujnik i zawór obejścia psują się tylko w BWR. Inne reaktory mają własne usterki (`Place::list`, `plant::Flaw`). Wyniki to gotowce prowadzone za zapotrzebowaniem, z usterką od 22:00. Kto naprawi ją po godzinie albo dwóch, ma 100 punktów. Nieznaleziona usterka kosztuje 45 punktów, więc bez niej nie da się dostać progowych 60. Próżne wyprawy ekipy kosztują kolejno 10, 35, 60 punktów i tak dalej: po jednej można mieć jeszcze 90 punktów, po dwóch najwyżej 55.

| Usterka | Po czym ją widać | Nikt jej nie znalazł |
|---|---|---|
| PWR, CANDU: rurka wytwornicy, do 40% przecieku jednej całkiem pękniętej w 4 h | alarm promieniowania w parze po kwadransie, rośnie dawka, po 2 h ubywa wody w stabilizatorze | SCRAM po 3–4 h |
| PWR, CANDU: prysznic stabilizatora, w 6 h do 15 kg/s w PWR i do 22 kg/s w CANDU | w karcie stabilizatora świeci prysznic razem z grzałkami, po 3 h spada ciśnienie | SCRAM: w PWR po niecałych 4 h, w CANDU po 3–4,5 h |
| PWR: roztwór boru, do 2 kg/s w 3 h | przybywa boru, automat go rozcieńcza i wyciąga pręty | po 3 h moc spada |
| CANDU: moderator, 3,5% na godzinę | wskaźnik moderatora opada | przy 90% automat wsuwa pręty |
| HTR: hel, 4% na godzinę | ciśnienie helu opada szybciej niż moc | SCRAM po niecałych 3 h |
| HTR: dmuchawa, do połowy przepływu w 4 h, staje po 8 h | kule coraz gorętsze przy tej samej albo mniejszej mocy | za dnia SCRAM po niecałych 4 h; w nocy, przy małej mocy, prąd zanika po 5–6 h, a SCRAM przychodzi po 8 h |

Prawdziwej rurki nie da się naprawić w czasie pracy: trzeba wyłączyć i schłodzić reaktor. W grze ekipa robi to od razu, a uciekły hel i ciężką wodę powoli dolewa.

Przy dwóch blokach usterka zaczyna się między 19:00 a 20:30. Ekipa, która ją znajdzie, tylko jej pilnuje, więc dalej rośnie ona o połowę wolniej. Naprawa trwa 4 godziny i liczy się tylko wtedy, gdy moc cieplna bloku jest poniżej 15%. Zepsute urządzenie jest wtedy odcięte. Procent brakującego prądu kosztuje 8 punktów zamiast 2, bo miasto jest większe, a każdy blok to połowa jego prądu.

Tempo usterek, krzywa zapotrzebowania i punktacja są przyjęte dla gry. W prawdziwym reaktorze poziom mierzy kilka niezależnych czujników, więc jeden zepsuty nie oszukałby zabezpieczeń.

## Promieniotwórczość

W zwykłej pracy woda reaktora niesie ślad z pojedynczych nieszczelnych prętów: 0,00005% lotnych produktów rozpadu z rdzenia. Pęknięte koszulki oddają 5%, a stopione paliwo 60%. Dalej wynosi je to, co ucieka z reaktora: woda w całości, para dziesięć razy słabiej, dopóki rdzeń jest pod wodą. Basen pod reaktorem BWR przepuszcza 2%.

Cała obudowa prawie nic nie oddaje. Oddaje ją upust gazu, dziura po wybuchu wodoru, rura pęknięta poza obudową, pęknięta rurka wytwornicy PWR albo brak obudowy. Alarm włącza się powyżej 50 µSv/h w obudowie i 1 µSv/h na zewnątrz, a w PWR także wtedy, gdy skażona jest para w wytwornicy.

Panel „Dawka na zewnątrz” przelicza te ułamki na jod-131, bo nim zwykle porównuje się awarie. Rdzeń ma go 1 PBq na megawat mocy cieplnej, tak jak w Czarnobylu: [3200 PBq, z czego uciekło ok. 1760 PBq](https://www.oecd-nea.org/rp/chernobyl/c02). Dla Fukushimy przyjęto [160 PBq z trzech bloków](https://world-nuclear.org/information-library/safety-and-security/safety-of-plants/appendices/fukushima-radiation-exposure), choć szacunki sięgają od 130 do 500 PBq. Dla Three Mile Island [ok. 15 kiurów](https://www.nrc.gov/docs/ML2009/ML20096A529.pdf), czyli 0,55 TBq.

Woda rozlana poza obudową zatrzymuje 90% jodu, a reszta uchodzi z parą. To przyjęta wartość. Miernik dawki nie odróżnia kałuży od chmury.

Te ułamki, progi i przeliczenie na dawkę są przyjęte, tylko co do rzędu wielkości. Nie ma pogody, zaniku jodu z czasem ani odległości innej niż ogrodzenie.

## Uproszczenia

- Pompy obiegowe TMI-2 zatrzymywano parami. W scenariuszu stają wszystkie naraz po 100 minutach.
- Póki zawór stabilizatora jest otwarty, a w obiegu jest para, wskaźnik poziomu idzie do 100%. To przyjęta reguła, a nie wynik obliczeń przepływu.
- Wodór w obudowie PWR zapala się raz, przy ustalonym stężeniu, i podnosi ciśnienie zawsze o 1,9 bar. Gotowa obudowa to wytrzymuje, za ciasna zaczyna przepuszczać.

- W samouczku „Warsztat: rdzeń” ucieczka neutronów z RBMK wychodzi za duża (ok. 7%, a w BWR 2,4%). Prawdziwy RBMK jest większy, więc powinno z niego uciekać mniej.
- RBMK, reaktor szkolny i reaktor testowy mają parametry dobrane tak, żeby przebieg przypominał znane zdarzenia. Nie są sprawdzone z danymi krok po kroku.
- Zbiornik na rysunku RBMK zastępuje kanały ciśnieniowe i walczaki.
- Stan reaktora przed wybuchem w Czarnobylu jest zadany z góry: mała moc, wyciągnięte pręty, słabnące pompy. Ilość ksenonu wynika z historii tej doby (połowa mocy, potem spadek prawie do zera), ale resztę reaktywności dobiera się tak, żeby reaktor był krytyczny przy wyciągniętych prętach. Bez wciśnięcia SCRAM ten reaktor w modelu też wybucha, po kilkunastu sekundach.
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
