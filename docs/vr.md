# Widok 3D

Elektrownia z rysunku w prawdziwym terenie, do oglądania na ekranie: na komputerze, na telefonie, a dla chętnych także w goglach. Stoi za płotem, z parkingiem, biurowcem i lasem dookoła. Okręt płynie nad dnem morza, a statek leci nad Ziemią. Budynki, obudowę, reaktor, urządzenia i rury można osobno przeciąć i zajrzeć do środka. Liczy ją ten sam model co grę, więc turbina, woda, para, pręty i świecenie rdzenia pokazują prawdziwy stan. Można zmieniać moc, zrobić SCRAM i wywołać awarię, od pękniętej rury po Czarnobyl.

## Jak otworzyć

### Z gry

**Gra na stronie** ma na komputerze i w goglach jeden przełącznik **2D | 3D | VR** w górnym pasku. **VR** widać tylko tam, gdzie przeglądarka zgłasza gogle. Nic się nie ładuje od nowa i nie otwiera się druga karta.

- **To ta sama elektrownia.** 3D pokazuje dokładnie tę chwilę, która jest w grze: moc, tempo, awarie, zniszczenia, wymianę paliwa i dyżur. Wybuch zaczęty w 2D można obejrzeć w 3D, a po powrocie trwa dalej.
- **Cały interfejs zostaje:** sterowanie, SCRAM, komunikaty, wykres dyżuru i karta lekcji leżą nad światem 3D. Dochodzą **Przekroje** i **Kamera**.
- **Rysuje się w 2D.** Wybranie elementu z listy wraca do rysunku. Gdy lekcja każe coś narysować, w 3D jest przycisk **Wróć do 2D**.
- **W projekcie** 3D pokazuje bieżący rysunek, także niezapisany. Rysunek, któremu czegoś brakuje, stoi zimny.
- **Pierwsze wejście** pobiera świat (5,4 MB) i pokazuje pasek postępu na przycisku. Gra działa w tym czasie dalej. Kto nie wejdzie w 3D, niczego nie pobiera.
- **W warsztacie** z lekcji przełącznika nie ma, bo leży tam pojedynczy element.

**Telefon** ma na końcu dolnego paska przycisk **3D**, który otwiera bieżący rysunek na osobnej stronie. Elektrownia rusza na niej od nowa na pełnej mocy. Powód: telefon nie utrzyma dwóch obrazów z karty graficznej naraz. Dlatego kartę ma zawsze tylko ta strona, którą widać: druga ją oddaje, a po powrocie bierze ją znowu w niecałą sekundę. Gra czeka w tym samym miejscu. Przełącznik w samej grze jest gotowy i można go sprawdzić, dopisując do jej adresu `?razem`.

**Gdy karta graficzna się zawiesi,** gra wraca do 2D i działa dalej, a do 3D wchodzi się jeszcze raz przyciskiem. Po drugiej awarii w ciągu dwóch minut Chrome odbiera kartę wszystkim stronom, także grze 2D. Schemat rysuje wtedy procesor, można grać dalej, a karta wraca sama po niecałych dwóch minutach.

**W goglach** stoisz przed elektrownią, a w ręku masz tablet z całą grą: z rysunkiem, lekcjami, komunikatami, dyżurem i SCRAM. Tablet dotyka się promieniem albo palcem. Przyciskiem **Widok** włącza się na nim przekroje i porę dnia, a kontroler drga przy każdym nowym komunikacie. Przełącznik na tablecie kończy sesję i wraca do 3D albo 2D. Przy pierwszym wejściu przeglądarka może poprosić o drugie naciśnięcie **VR**, bo wpuszcza do gogli tylko zaraz po kliknięciu.

**Program na PC** ma przycisk **Widok 3D**, który otwiera rysunek w domyślnej przeglądarce. Nie potrzebuje internetu ani Pythona, bo stronę ma w sobie. Widok działa, dopóki gra jest włączona, a elektrownia rusza w nim od nowa na pełnej mocy. Gdy przeglądarka się nie otworzy, adres trafia do schowka.

**Zaliczone zlecenia.** Po zaliczonym dyżurze i przy obrazku „Jest” na stronie zlecenia jest przycisk **Zobacz w 3D**. Otwiera tę elektrownię na osobnej stronie do oglądania. Zlecenie na dwa bloki go nie ma, bo gra nie zapisuje dla niego zaliczonej elektrowni.

### Bez gry

Strona [bzoz.github.io/pplant-pub/vr](https://bzoz.github.io/pplant-pub/vr/) służy do samego oglądania i otwiera się od razu z gotową elektrownią. Tylko ona umie też postawić ją na prawdziwym stole (AR). Na dużym ekranie prowadzi do niej też napis „Widok 3D” w rogu strony gry, zanim gra się wczyta.

- **Lista** ma gotowe elektrownie, rysunek z gry, zaliczone zlecenia pod nazwą miasta i zamówioną mocą, a pod nimi projekty i kopie robocze. Uszkodzony zapis zlecenia ma dopisek „uszkodzony plik”.
- **Wczytaj plik z gry** przyjmuje plik z katalogu `projekty`. Można go też upuścić na stronę. Zaliczone zlecenia to `zlecenie-1-zaliczone.txt`, `zlecenie-2-zaliczone.txt` i tak dalej; numer nie zawsze zgadza się z kolejnością w menu.
- Strona tylko czyta zapisy. Niczego w nich nie zmienia i nigdzie ich nie wysyła.

### Ze źródeł

```
bash tools/web.sh vr      # raz, a potem po zmianach w src/ i web/vr/
cargo run --release       # gra sama znajdzie stronę w target/web/vr i pokaże przycisk
```

Bez pierwszego kroku gra buduje się i działa jak zwykle, tylko bez przycisku. Program ze stroną w środku robi `ELEKTROWNIA_WIDOK=target/web/vr cargo build --release`; tak składa go CI.

Do pracy nad samą stroną służy `python tools/vr.py`. Otwiera http://localhost:8093/vr/, podaje świeże pliki z `web/vr` i zapisy z katalogu `projekty`. Inny port: `python tools/vr.py 9000`, bez otwierania przeglądarki: `--cicho`.

### Dopiski do adresu

| Dopisek | Działanie |
|---|---|
| `?n=1` | od razu elektrownia o tym numerze: 0 BWR, 1 PWR, 2 RBMK, 3 CANDU, 4 HTR, 5 basen, 6 reaktor testowy, 7 okręt, 8 statek, 9 duży BWR |
| `?plik=zlecenie-2-zaliczone.txt` | od razu ten zapis z gry: z pamięci przeglądarki albo z katalogu `projekty`; `widok-3d.txt` to rysunek, z którym gra otworzyła widok |
| `?pora=noc` | od razu noc; tak samo `dzien` i `zmierzch` |
| `?hala` | z basenem na paliwo, suwnicą i placem; PWR i RBMK otwierają się tak bez dopisku |
| `?en`, `?pl` | po angielsku, po polsku |
| `?okno` | bez przycisku „Gra”; dopisuje go program na PC |
| `?pomiar` | w panelu w goglach widać klatki na sekundę, wywołania i trójkąty |
| `?ostrosc=0.8` | mniejszy obraz w goglach, gdyby brakowało szybkości (1 to normalny) |
| `?sito` | wybieranie widocznych części z samodzielnych gogli włączone także gdzie indziej, do prób |
| `?styl=lowpoly` | oszczędne bryły o płaskich ściankach w barwach rysunku 2D, opisane w [styl-lowpoly.md](styl-lowpoly.md); `zwykly` to wygląd zwykły. Bez dopisku i wyboru jest low-poly. Dopisek ma pierwszeństwo przed wyborem przyciskiem **Wygląd** |
| `?wnetrze=sale` | stary spacer po osobnych salach także w PWR i RBMK; bez dopisku chodzi się w nich po modelu, który widać z zewnątrz, opis w [Spacer po tym samym modelu](#spacer-po-tym-samym-modelu). Skrypty, które wypiekają światło sal, biorą `sale` |
| `?tryb=telefon` | na komputerze to samo co na telefonie: najpierw prosta bryła, potem kolejne stopnie |
| `?tryb=lekki` | lżejszy świat na słabszą kartę; są też `pelny` i `najlzejszy` |
| `?diagnoza` | na ekranie karta graficzna, jej granice, tryb, pamięć, czasy i ostatnie kłopoty, do zrobienia zrzutu; nic nie jest wysyłane |

Łączy się je znakiem `&`, na przykład `?n=1&pomiar`.

Gra też zna trzy: `?3d` otwiera ją od razu w widoku 3D (na telefonie otwiera tę stronę), `?razem` włącza przełącznik także na telefonie, a `?diagnoza` pokazuje na jednym ekranie stan obu widoków.

## Obsługa

**Ujęcia:** **Całość**, **Z drona** (powoli krąży), **Z ziemi** (z wysokości oczu człowieka), **Reaktor** i **Maszynownia**. Dwa ostatnie same otwierają ściany. Okręt ma zamiast tego **Z góry** i **Z dna**, a statek **Z góry** i **Z boku**. Miejsce na ziemi strona wybiera sama: najchętniej za płotem od środka, z dala od drzew i latarni. Odległość liczy się z wymiarów elektrowni i wolnego miejsca obok panelu, więc każda mieści się w kadrze, także na stojącym telefonie. Ujęcie **Maszynownia** jest tylko wtedy, gdy są jakieś maszyny.

**Mysz:** przeciąganie obraca, prawy przycisk przesuwa, kółko przybliża do miejsca pod kursorem. Kliknięcie elementu pokazuje liczby, a podwójne podchodzi do niego. Klawisze 1–5 włączają kolejne przekroje, spacja zatrzymuje czas, a Home wraca do całości.

Przyciski **Wygląd: zwykły** i **Wygląd: low-poly** zmieniają wygląd świata bez utraty stanu elektrowni i miejsca kamery, a przeglądarka pamięta wybór. Są też w oknie „Miejsca” podczas spaceru i w karcie „Kamera” w grze.

Przyciski **Dzień**, **Zmierzch** i **Noc** zmieniają porę dnia, a **Dźwięk: tak** wyłącza i włącza odgłosy awarii.

**Dotyk:** jeden palec obraca, dwa przybliżają i przesuwają, dotknięcie elementu pokazuje liczby. Na telefonie widać na początku tylko listę i ujęcia. Resztę otwiera **Więcej**.

Kamera nie schodzi pod ziemię, także na pagórku i nad dnem morza. Może odjechać na dwanaście długości elektrowni i podejść na dwa metry. Gdy system prosi o mniej ruchu, ujęcia zmieniają się od razu, a dron nie krąży.

Panel ma dwie zakładki: Przekroje i Sterowanie.

## Duży BWR, 2000 MW

To największa elektrownia z gry, zbudowana tym samym wzorem, który sprawdza zlecenie na 2000 MW. Ma dwie części, których nie mają gotowce:

- **Podgrzewacz wody.** Para z upustu turbiny opływa rurki z wodą zasilającą i skrapla się na nich. W przekroju widać rurki, przegrody i skropliny na dnie, a obok pompkę, która je zabiera. Woda wchodzi chłodniejsza, a wychodzi cieplejsza.
- **Turbina niskoprężna.** Stoi na tym samym wale, przed generatorem. Pod nią leży osuszacz: para skręca między blachami, krople zostają i spływają na dno, a sucha para idzie szyją w górę na łopatki.

Rura między turbinami ma dwa czerwone pasy, a rura z upustu czerwony i pomarańczowy. Karta pokazuje m.in. ile wody jest jeszcze w parze i ile ciepła oddał podgrzewacz.

Ta elektrownia ma też wszystkie zabezpieczenia ze zlecenia: diesel stoi wysoko, a gaz z obudowy wychodzi przez filtr. Dlatego po fali z Fukushimy diesel dalej pracuje i rdzeń się nie topi, a gdy stopi się go przyciskiem, hala zostaje cała.

## Sterowanie i awarie

Zakładka **Sterowanie** jest taka sama na ekranie i w goglach: SCRAM, moc zadana, awarie właściwe dla tej elektrowni, „Od nowa”, ostatnie zdarzenia i zegar. Okręt ma mniej awarii, a statek z silnikiem rakietowym tylko przekroje.

| Przycisk | Gdzie | Co widać |
|---|---|---|
| SCRAM | wszędzie poza rakietą | pręty wchodzą, rdzeń gaśnie do ciepła powyłączeniowego |
| Pęka rura przy reaktorze | PWR, CANDU, okręt | strumień pary i wody, mgła w obudowie, woda zbiera się na dnie; w PWR dno jest przedtem suche |
| Pęka rura parowa | z turbiną | strumień pary, kłęby pod dachem hali albo w obudowie i słupy z wentylatorów na dachu; im większy wyciek, tym więcej |
| Pęka rura basenu | basen | woda ucieka z basenu |
| Zawór bezpieczeństwa | BWR | bąble w wodzie na dnie obudowy |
| Three Mile Island | PWR | zawór stabilizatora się zacina, zbiornik zrzutowy wrze, po ok. 2 min pęka jego membrana i para idzie do obudowy, woda ucieka, rdzeń się odsłania |
| Brak prądu | wszędzie | światła gasną, pompy stają, po kilku sekundach rusza diesel |
| Topi się rdzeń | duże reaktory wodne | odsłonięty rdzeń, stop na dnie zbiornika, potem na betonie |
| Fukushima | BWR, PWR | trzęsienie, fala z daleka zalewa całą okolicę, brak prądu, stopienie, wybuch wodoru |
| Noc w Czarnobylu | RBMK | zatruty rdzeń przy małej mocy; SCRAM naciska gracz |
| Rozbiegana turbina | z turbiną | wał przyspiesza ponad miarę, wirnik niskoprężny pęka, przebija kadłub i dach |
| Praca na własne potrzeby | z turbiną | burza zrywa linie, miasto na wzgórzu za rzeką gaśnie, a blok żywi tylko siebie; drugie naciśnięcie budzi pierwszą dzielnicę |
| Wyrwany pręt | wszędzie poza kulowym | nagły skok mocy; w RBMK kończy się wybuchem |
| Wyłącz wszystko | kulowy | reaktor sam przygasa, nic się nie topi |

- **Skutki.** Co wybuch wodoru robi z BWR i PWR, opisuje rozdział „Bloki BWR i PWR”, a co dzieje się w RBMK, rozdział „Blok RBMK”. Kawałki dachu, ścian i kopuły lądują na trawie, drodze i sąsiednim dachu.
- **Ruiny** zostają do „Od nowa”. Po wybuchu pozostałe awarie są wyszarzone, bo nie ma już czego psuć.
- **Czas.** Długie awarie same włączają 60× albo 600×, a przy ważnym zdarzeniu zwalniają na 4–13 s do 1×. Gdy urządzenie nie nadąża z liczeniem, tempo spada i zegar to pokazuje.
- **Burza.** W „Pracy na własne potrzeby” i na dyżurze z burzą robi się ciemno, pada, a piorun trafia w słup linii w chwili, gdy sieć się urywa. Na stronie kończy ją „Od nowa”. W goglach i przy ustawieniu „mniej ruchu” nie ma błysku: chmury powoli jaśnieją.
- **Przekroje** działają także podczas awarii i na ruinach.
- **Alarmy w grze.** Lista palących się alarmów wisi nad widokiem 3D tak samo jak nad schematem. Znika, gdy otwarta jest karta **Widok**, **Przekroje**, **Kamera** albo karta elementu.
- **Wymiana paliwa.** Przyciski widoku suwnicy (**Reaktor**, **Basen** i pozostałe) ruszają kamerę 3D na to samo, co kadr 2D, i zdejmują ściany. Kamera idzie dalej za hakiem, dopóki gracz sam jej nie ruszy, a po wyjściu z obsługi paliwa wraca do całości.
- **Ekran.** Po wybuchu kamera lekko drży i przez 9 s odjeżdża, żeby było widać dym. Wybrane w tym czasie ujęcie też kończy się odjazdem. Z ziemi kamera cofa się tylko do płotu albo drzewa, a dalej poszerza kadr. Wystarczy ruszyć widokiem, a odjazd się kończy. Gdy system prosi o mniej ruchu, kamera stoi.
- **Wygoda w goglach.** Kamera i panel stoją. Trzęsie się tylko elektrownia: zmniejszona najwyżej 2–3 mm, a w prawdziwej wielkości ok. 5 cm. Nie ma błysku, a blask narasta stopniowo i nie obejmuje całego widoku.

## Bloki BWR i PWR

Stoi tu to samo, co na płaskim rysunku, a rzeczy, które tam leżą jedna na drugiej, w 3D mijają się w głębi:

- **Strop nad basenem** w obudowie BWR. Przechodzą przez niego pionowe rury, którymi para z rozszczelnienia schodzi pod wodę. Gdy w obudowie rośnie ciśnienie, u ich wylotów widać pęcherze.
- **Dwa agregaty.** Drugi stoi obok pierwszego albo za nim, zawsze na tym samym piętrze, bo od wysokości zależy, czy zaleje je fala. Wydech każdego wychodzi przez ścianę i idzie ponad dach.
- **Drugi wtrysk** po drugiej stronie reaktora. Łączy się z rurą, która już tam wchodzi.
- **Podpory.** Wytwornica i stabilizator stoją w betonowych szybach, pompy na cokołach, skraplacz i chłodnia na fundamentach. Szyny suwnicy leżą na wspornikach ścian, a tor na dworze ma dach.
- **Osłona biologiczna**, czyli gruby betonowy mur dookoła zbiornika.

**Fukushima.** W BWR wodór zrywa górę budynku: dach i płyty odlatują, zostaje goły szkielet, a niższe piętra i obudowa stoją. W PWR wybuch rozrywa kopułę. Tak samo jest w modelu gry: w ciemnej elektrowni nie ma iskry, więc wodoru zbiera się dużo.

**Three Mile Island** z zewnątrz wygląda spokojnie, jak naprawdę. Wszystko dzieje się w środku: rdzeń się odsłania, obudowę wypełnia mgła, a po blisko trzech godzinach wodór spala się pod kopułą i ściany to wytrzymują.

## Blok RBMK

W RBMK nie ma jednego zbiornika z wodą. Przekrój pokazuje to, co płaski rysunek w grze, z głębią:

- **Suchy blok grafitu** w betonowym szybie. Woda płynie tylko w kanałach: od dołu czysta, a im wyżej, tym więcej w niej pary. Pręty mają własne kanały, a pod nimi widać grafitowe końcówki, jeśli projekt je ma.
- **Górna i dolna płyta** ze stali i betonu. Na podłodze hali widać kolorowe pokrywki kanałów.
- **Rurki** od kolektora do kanałów i od kanałów do walczaka. Za płaszczyzną cięcia stoją następne rzędy.
- **Walczak** z lustrem wody, rura opadowa, pompa obiegowa z wysokim silnikiem i kolektor.
- **Zawór bezpieczeństwa i basen** pod reaktorem. Gdy zawór się otwiera, para wychodzi dziurkami pod wodą.

Walczak, pompa, zawór i basen mają własne karty z liczbami. Uproszczenia są te same co w grze: jeden walczak zamiast czterech, jedna pompa zamiast ośmiu i kilkadziesiąt rurek zamiast ponad trzech tysięcy.

## Noc w Czarnobylu

„Noc w Czarnobylu” zmienia porę na noc, a „Od nowa” przywraca poprzednią. Tak samo jest w widoku 3D wewnątrz gry; na dyżurze pora wynika z zegara dyżuru. Po wybuchu gra mówi, co się stało, zamiast dalej prosić o SCRAM. Po naciśnięciu SCRAM:

| Czas od pierwszego wybuchu | Co widać |
|---|---|
| −2,5 s | moc skacze z kilku procent do ok. 18 razy znamionowej (tak liczy model gry; dla Czarnobyla szacuje się nawet 100 razy), budynek drży, przez podłogę hali wali para |
| 0 s | pękają kanały, para podrzuca górną płytę, zrywa rurki do walczaka, podłogę hali i dach nad nią, a potem bije słupem w niebo |
| 2,3 s | drugi wybuch: błysk, kula ognia, fala z kurzem po ziemi; rozlatuje się dach, górne ściany i ściana przy reaktorze, a dolna płyta z resztą rdzenia zapada się i zgniata podpory i kolektor |
| 2,5–10 s | grafit, paliwo i płyty lecą, dymią, odbijają się i spadają na dachy i teren; w 6,5 s górna płyta spada z powrotem do szybu i staje na sztorc, ok. 15° od pionu, ze sterczącymi resztkami rurek |
| potem | odsłonięty, żarzący się rdzeń, palący się grafit, słup dymu, bladoniebieska poświata, pożary na dachu maszynowni i na ziemi, sadza na ścianach |

Zgadza się to z opisem katastrofy: dwa wybuchy w odstępie 2–3 s, górna płyta ważąca ok. 1000 t (z kanałami i rurkami ok. 2000 t), wyrzucony grafit i paliwo, ponad pięć pożarów na dachach, płyta zaklinowana ok. 15° od pionu, a dolna osunięta o ok. 4 m. Źródła: [World Nuclear Association](https://world-nuclear.org/information-library/safety-and-security/safety-of-plants/appendices/chernobyl-accident-appendix-1-sequence-of-events), [INSAG-7](https://pub.iaea.org/MTCD/publications/PDF/Pub913e_web.pdf), [opis sarkofagu](https://en.wikipedia.org/wiki/Chernobyl_Nuclear_Power_Plant_sarcophagus).

Świadome uproszczenia:

- Budynek to schemat z gry, a nie kopia czwartego bloku: jedna hala reaktora, obok maszynownia i chłodnia, której prawdziwy blok nie miał.
- Dolna płyta osiada tu o ok. 1,3 m, bo tyle miejsca ma na rysunku.
- Płaski widok w grze ma odstęp 1,6 s między wybuchami, a tu jest 2,3 s.
- Falę uderzeniową widać jako bladą bańkę. Naprawdę widać by było głównie kurz.
- Przyczyny drugiego wybuchu nie są pewne (para, wodór albo skok mocy). Tu jest po prostu wybuchem.
- Ludzi po wybuchu nie widać. To decyzja, a nie obraz tego, co się stało.

## Nastawnia

Do sterowni bloku można wejść. Sala ma prawdziwe wymiary, a przyrządy czyta się z 40 cm. Są cztery wzory:

| Elektrownia | Sala |
|---|---|
| RBMK | wygięty pulpit, ściana z mapą kanałów, zegary położenia prętów (selsyny), AZ-5 pod klapką |
| PWR, BWR | zachodnia nastawnia z lat siedemdziesiątych: podkowa z zielonych tablic, obraz wszystkich prętów, schemat namalowany między przyrządami |
| CANDU, HTR | nowoczesna sala 17 × 13,4 m: cztery obrazy na ścianie, cztery stanowiska po pięć ekranów, osobny pulpit ze zwykłymi wskaźnikami i pulpit ciężkiej awarii |
| basen, reaktor testowy, okręt, statek | mała podkowa z siedmiu pulpitów; na okręcie i statku w stalowym przedziale z rurami pod sufitem |

- **Mówi prawdę.** Wskaźniki, zapisy na papierze, lampki i okienka biorą liczby z symulacji. Przyrząd, dla którego symulacja nie ma liczby, stoi na zerze i nazywa się „Rezerwa”. Tak samo jest z pokrętłami: pompami i zaworami steruje automat, więc pokazują stan, ale nie dają się przekręcić.
- **Co działa.** SCRAM (najpierw klapka, potem przycisk), moc zadana, „Potwierdź”, „Cisza”, próba lampek, a na stanowisku instruktora awarie, tempo czasu i „Od nowa”.
- **Skąd to wiadomo.** Przez pierwsze 10 s bursztynowe obwódki pokazują wszystko, co działa. Potem przywołuje je przycisk **Pokaż, co działa** (w goglach na tablicy z miejscami).
- **Podejście.** Na liście miejsc są **Pulpit reaktora** i **Pulpit instruktora**. Stuknięcie w przyrząd dalej niż 1,7 m prowadzi do niego dookoła mebli, a na ekranie oczy pochylają się nad pulpitem, żeby dało się przeczytać napisy. Dopiero drugie stuknięcie go naciska.
- **Okienka alarmowe.** O szesnastu decyduje [lista alarmów z modelu](model.md#alarmy), ta sama co na schemacie: stan niesie maskę palących się (89) i numer pierwszego (90), a układ nazwy i zdania (`alarms`). Nowe okienko miga do „Potwierdź”. Przy alarmie, od którego zaczęła się seria, świeci niebieska listwa pod napisem, a dymek mówi, co alarm znaczy. Pozostałe okienka, na przykład SCRAM albo „Pracują akumulatory”, mają warunki w `sterownia/sygnaly.js`.
- **Brak prądu.** Gaśnie światło główne, zapala się awaryjne, a przyrządy działają z akumulatorów.

Moduł to `web/vr/sterownia.js`, a jego umowa ze stroną jest opisana na początku pliku. Światło liczy wcześniej Blender: `python tools/sterownia/swiatlo.py rbmk` (także `zachodnia`, `nowa`, `mala`, `okret`). Po każdej zmianie bryły trzeba to powtórzyć, bo mapa pasuje tylko do tej samej sali. Bez tego konsola pokaże ostrzeżenie, a sala dostanie płaskie światło.

## Spacer: wejście do środka

Żółty przycisk **Wejdź do środka** jest w rogu strony 3D i nad światem w grze (na małym ekranie w karcie **Kamera**). Od tej chwili jesteś w elektrowni w skali 1:1, z oczami na wysokości 1,7 m. To ta sama symulacja: wirnik ma obroty z modelu, zegary pokazują jego liczby, a po braku prądu gasną lampy.

| Elektrownia | Co jest w środku |
|---|---|
| wszystkie lądowe z turbiną | hala turbin z galerią, zapasowym wirnikiem na stojakach i poziomem skraplacza, korytarz, nastawnia, teren i dach |
| RBMK | hala z płytą z ruchomych klocków, maszyna do wymiany paliwa, basen z kasetami wiszącymi pod wodą na belkach |
| PWR | kopuła: zamknięty reaktor (pokrywa ze śrubami, osłona napędów, kanały powietrza i płyta nad nimi) w suchym basenie, pompy, wytwornice, stabilizator, suwnica, poziom rur pod posadzką, śluza |
| BWR | piętro wymiany paliwa z basenem i osuszaczem na odkładni |
| CANDU | czoło reaktora z 380 kanałami i maszyną do wymiany paliwa |
| HTR | pokrywa reaktora, dmuchawa i gablota z kulami paliwa |
| basen szkolny | otwarty basen z poświatą i mostkiem nad rdzeniem |
| mały reaktor testowy | pokrywa z napędami prętów i bloki osłony |
| okręt | przedział maszynowy z dwoma turbozespołami, za grodzią centrala |

Własny projekt gracza dostaje sale według rodzaju reaktora, a ich wielkość według mocy: od jednej do czterech części niskoprężnych turbiny, trzy albo cztery pętle w PWR. Silnik rakietowy nie ma pomieszczeń, więc zamiast wejścia pojawia się wyjaśnienie.

| Sterowanie | Działanie |
|---|---|
| kliknięcie | mysz obraca głową; kliknięcie prosto w przyrząd nastawni naciska go |
| WASD albo strzałki, Shift | chodzenie, szybciej |
| E | naciska to, na co patrzysz |
| M | lista miejsc do skoku |
| Esc | puszcza mysz, a drugi raz wychodzi |
| dotyk | przeciąganie rozgląda, stuknięcie w podłogę prowadzi w to miejsce |
| gogle: spust | łuk teleportu; gdy płynny ruch jest wyłączony, także lewa gałka w przód |
| gogle: lewa gałka | płynny ruch, wciśnięta: bieg; można go wyłączyć |
| gogle: prawa gałka w przód i w tył | podnosi i opuszcza oczy, od 0,5 do 3 m nad podłogą; gra pamięta wysokość, więc można chodzić na siedząco |
| gogle: prawa gałka w bok | płynny obrót; na tablicy z miejscami można włączyć zamiast niego skok o 30° |
| gogle: palec albo koniec kontrolera | naciska przyrządy w nastawni |
| gogle: B albo Y | tablica z miejscami i ustawieniami |

**Na dachu** stoisz na niskim dachu obok elektrowni, tam, skąd w jednym kadrze mieszczą się budynki i chłodnia (`_taras` w `teren.js`). Z dachu samej hali chłodni nie widać, bo zasłania ją krawędź.

Drzwi otwierają się same. Ściany, maszyny i barierki zatrzymują, schody działają. W goglach przy płynnym ruchu boki obrazu ciemnieją (można to wyłączyć), a kamera nigdy nie drga. Makieta z chwytaniem i powiększaniem zostaje jako drugi tryb: wraca do niej **Wróć do makiety**.

**Nastawnia steruje grą.** W samej grze przycisk z pulpitu naciska ten sam przycisk, który jest w panelu obok rysunku (`src/app/reach.rs`), więc lekcje, zlecenia i dyżury blokują go tak samo.

**Awarie od środka.** Syrena i bursztynowe koguty (jeden błysk na 1,4 s), para albo woda z pękniętej rury po tej stronie, po której pękła, mgła, która opada przez minutę, skaczące klocki na płycie RBMK, lustro basenu szkolnego opadające razem z wodą. Do tego:

| Co się stało | Co widać i słychać w środku |
|---|---|
| Rozerwana turbina | dziura w kadłubie i w dachu, łopatki na posadzce, pożar oleju albo wodoru, dym pod dachem, zraszacze; w innych salach drżenie i kurz z sufitu |
| Praca na własne potrzeby | za oknami hali turbin burza i ciemne miasto, które zapala się po kawałku; po szybach spływa woda |
| Woda w obudowie PWR | deszcz ze zraszaczy, woda w misie pod reaktorem, rekombinatory; włącza je „Wyposażenie obudowy” |
| Wybuch RBMK, wodór w BWR | z każdej sali: światło gaśnie i wraca słabsze, kurz, spadające płyty sufitu, dźwięk zza muru, dawkomierz i karta „Reaktor wybuchł” z przyciskiem **Zobacz z zewnątrz** |
| To samo, gdy stoisz w hali reaktora | skaczące klocki, wyrwany dach i niebo nad głową, szyb z pokrywą postawioną prawie pionowo, żarzący się grafit; po ok. 17 s spacer sam wyprowadza cię na zewnątrz |

Na ekranie obraz drży krótko i lekko, a przy ustawieniu „mniej ruchu” wcale. W goglach kamera stoi: drżą tylko lampy, wskazówki i to, co leży. Nie ma błysków ani ludzi. Dawkomierz pokazuje przed wybuchem wartości z modelu, a po wybuchu RBMK wartości dla danego miejsca, wzorowane na pomiarach z Czarnobyla.

### Układ jak na schemacie

Kto zna rysunek 2D, ma od razu wiedzieć, gdzie jest. Korytarz biegnie więc z tyłu elektrowni, wzdłuż osi rysunku, a drzwi do hal są w tej samej kolejności co na schemacie. Nastawnia jest po drugiej stronie korytarza. Rzuty z góry: na górze tył, na dole przód, czyli strona, z której ogląda się rysunek.

```
PWR                    [ nastawnia ]
  ═════════════════════════╧═══════════════════ wyjście na tyły
  korytarz   ╤             ╤                ╤
         [ basen ]─ ─( kopuła, śluza )─ ─[ hala turbin:  turbina → generator ]
                                                              ╧ wejście od frontu

RBMK, BWR, CANDU, HTR  [ nastawnia ]
  ═════════════════════════╧═══════════════════ wyjście na tyły
  korytarz        ╤                         ╤
         [ basen, reaktor ]─ ─ ─ ─ ─ ─ ─ [ hala turbin:  turbina → generator ]
                                                              ╧ wejście od frontu
```

- **Kto wychodzi z korytarza do hali, patrzy na rysunek od tyłu.** Reaktor ma po prawej, turbinę po lewej, a para płynie od reaktora do turbiny. W samych halach strony też się zgadzają: basen BWR i RBMK leży dalej od turbiny, w kopule PWR rury idą w stronę turbiny, a czoło CANDU jest z boku, bo kanały na rysunku są poziome.
- **Projekt z turbiną po lewej** (`strona` w `plan.js`) dostaje cały układ odbity. Odbija się gotowa sala, a nie jej bryła (`odbita` w `pokoj.js`), więc światło zostaje to samo, a napisy i tarcze zegarów są czytelne. Tak samo, na stałe, odbite są hala HTR i mały reaktor, bo w ich bryłach para wychodziła w złą stronę.
- **Na teren wychodzi się dwiema drogami.** Brama w ścianie z oknami hali turbin to brama z przodu makiety. Koniec korytarza to drzwi z tyłu, przy podjeździe za halą.
- **Mapka „tu jesteś”** (`mapka.js`) ma te same budynki i maszyny co rysunek, a nad nimi, czyli z tyłu, korytarz i nastawnię. Strzałka pokazuje, gdzie stoisz i w którą stronę patrzysz. Dotknięcie części mapki przenosi do tej sali. Na dużym ekranie mapka leży w rogu i można ją schować, na telefonie jest w oknie **Miejsca**.

### Spacer po tym samym modelu

Od wersji 0.4.4 domyślnie, ale tylko w PWR i RBMK z halą paliwa (basen i suwnica); reszta elektrowni, a także PWR i RBMK po wyłączeniu hali, ma osobne sale. Schemat 2D, widok z zewnątrz i spacer pokazują tu te same urządzenia w tych samych miejscach, w tych samych barwach i w tej samej chwili, także przy wymianie paliwa. Gdy schemat kłóci się z prawdziwą elektrownią, wygrywa schemat.

- **Wszystko jest całe i zamknięte.** W spacerze nie ma przekrojów. Miejsce poznaje się po rurach w barwach ze schematu, po ich tabliczkach i przepływomierzach, po napisach, wodowskazach i tablicach z liczbami z modelu. Wnętrze widać tylko tam, gdzie naprawdę jest otwarte: basen z góry, szyb przy wymianie paliwa, dziury po awarii.
- **Dokąd można wejść.** PWR: cztery poziomy w obudowie, pokrywa reaktora, góra wytwornicy i stabilizatora, brzeg basenu, dostawa paliwa, hala turbin z galerią przy skraplaczu. RBMK: podłoga hali z napędami prętów, brzeg basenu, wtrysk, dach nad walczakiem, pokój walczaka i pompy, hala turbin. W obu: wnętrze chłodni kominowej i nastawnia, która jest dotychczasową salą.
- **Rury są podpisane tak jak w prawdziwej elektrowni.** Na opaskach wisi tabliczka: co płynie, dokąd albo skąd, i mała strzałka kierunku. Nazwy są te same co na schemacie. Na głównych rurach stoi przepływomierz: tarcza ze wskazówką, szkiełko z wirnikiem, liczba kg/s z modelu i słowo „płynie”, „stoi” albo „wstecz”. Gdy z żadnego pomostu nie dałoby się go odczytać na rurze, stoi obok na stojaku, połączony z nią rurką.
  - **Miejsca dobierają się same** (`opisy.js`) z punktów, nazw i ról rur w modelu. Kandydaci leżą na prostych odcinkach, a promienie od oczu gracza mówią, z którego miejsca na liście i z którego pomostu widać całą nazwę. Płyta nie wchodzi w nic, nie zasłania istniejących tablic i omija przyciski na ekranie. Gdy przeszkadza słup, odsuwa się w bok albo przed niego na dłuższych ramionach. Po zmianie trasy rury nic nie trzeba poprawiać.
  - **Po zatrzymaniu pomp** wskazówka spada, a wirnik staje. W obiegu reaktora zwalnia tylko do obiegu naturalnego (PWR 12%, RBMK 25%), bo tyle zostaje w modelu.
  - **Bez wskaźnika, z samą tabliczką** są rury, dla których model nie liczy kilogramów na sekundę: rura stabilizatora, zrzut pary do wody, a w RBMK także rura za pompą i rurki kanałów.
- **Zbiornik zrzutowy** leży w PWR na suchej podłodze obudowy, pod najniższym pomostem, i ma własne miejsce na liście. Tablica na barierce pokazuje jego temperaturę, ciśnienie i stan membrany, a lampka na wierzchu świeci na zielono, na żółto (gorąca woda) albo na czerwono (membrana pękła). Po pęknięciu z króćca bije para. Pomost na górze stabilizatora kończy się przed rurą zrzutową.
- **Chłodnia** jest na schemacie dużo mniejsza niż w rzeczywistości, więc w środku ma własną skalę: za drzwiami śluzy komin robi się cztery razy większy, do 90 m. Pierwszy krok stawia przy drzwiach, skąd widać naraz basen, pomost w snopie światła i wylot; kąt widzenia jest tu szerszy niż w innych miejscach. W goglach nikt nie pochyla głowy za gracza, więc wylot pokazuje się dopiero, gdy sam spojrzy w górę.
  - **Woda i para** zależą od modelu: ulewa pada, dopóki płynie obieg, a pary jest tyle, ile ciepła oddaje chłodnia. Po wyłączeniu reaktora para znika i widać komin aż po wylot. Szum ulewy jest tak głośny jak turbina w swojej hali.
  - **Zraszacz wisi nisko**, 10 m nad pomostem, a wyżej komin jest pusty, jak w prawdziwej chłodni. Na schemacie i w przekroju rury zraszające są wyżej, na wysokości wlotu; w środku tych rur nie widać (`Solid.osobno`), a ciepła woda schodzi od wlotu rurą po ścianie. Nad pomostem nic nie pada i nic nie zasłania wylotu.
  - **Skalę** dają drabina z koszem i lampą co 9 m, galeria z drzwiami i człowiekiem oraz ptaki pod wylotem.
- **Pomost pod dachem** (`pomost-gorny.js`) biegnie wzdłuż całej elektrowni, od końca hali paliwa nad basenem i reaktorem, przez drzwi w ścianie, do końca hali turbin. Wchodzi się schodami przy basenie albo drabiną z poziomu turbiny. Na liście **Miejsca** są trzy punkty: nad basenem, nad reaktorem (w PWR nad obudową) i nad turbiną. W PWR hala turbin jest niższa, więc przed drzwiami są schodki w dół. Gdy we własnym projekcie pod dachem nie ma na pomost miejsca, nie powstaje.
- **Drabiny**: W i S albo jedno stuknięcie. Skacząc po liście **Miejsca** można je ominąć.
- **Turbina, generator i skraplacz** na liście **Miejsca** stawiają z boku, żeby było widać całą maszynę. Skraplacz ogląda się z poziomu pod nim, z tylnego rogu hali.
- **Wybuch** wyrzuca gracza na dwór, gdy budynek już leci, a ruiny ogląda się stamtąd. Kto stoi wtedy w chłodni, zostaje w niej.

| Plik | Rola |
|---|---|
| `zgodnie.js` | jeden przełącznik: `DOMYSLNIE` włącza to wszystkim, `TYPY` mówi, którym elektrowniom |
| `uklad.js`, `uklad-rbmk.js`, `pomost-gorny.js`, `chlodnia.js` | gdzie stoją pomosty, schody, drabiny, drzwi i tablice: obudowa PWR i hala turbin, blok RBMK, pomost pod dachem, chłodnia |
| `komin.js` | wnętrze chłodni: beton, światło z wylotu, woda, ulewa, para i ptaki, każde z własnym tanim shaderem |
| `pomosty.js` | z czego się składają oraz mury, od których gracz się odbija; powstają z samej geometrii |
| `otuliny.js`, `szczegoly.js` | rury w barwie tego, co w nich płynie, wodowskazy i kontrolki, ruch wskazówek i wirników; podpory, korytka, lampy, gaśnice |
| `opisy.js` | tabliczki i przepływomierze na rurach oraz dobór ich miejsc |
| `paliwo.js` | hala paliwa jak na schemacie: basen, stojaki, suwnica albo maszyna, pojemniki, dostawa i plac |
| `wnetrza/model.js`, `wnetrza/wskazniki.js` | chodzenie po modelu, miejsca, tablice z liczbami |

Miary wynikają z układu elektrowni, a nie z liczb wpisanych pod jedną z nich. Kolejny typ wymaga własnej funkcji układu dla swojego reaktora, takiej jak `przyBloku`, i wpisu w `TYPY`; hala turbin, chłodnia, rury i tablice działają bez zmian. Pomosty powstają dopiero przy pierwszym wejściu. Klatka 1280 × 720 na mocnej karcie (RTX 5080) trwa 1,0 ms wobec 0,7 ms w dotychczasowym spacerze; na telefonie tego nie zmierzono. Nowe wnętrze chłodni w trybie telefonu, na tej samej karcie i z czterokrotnie powiększonym bokiem obrazu, kosztuje w tych samych miejscach od połowy do 105% poprzedniego: beton zasłania droższą makietę, a zasłony ulewy i snop mają na telefonie połowę warstw. Prawdziwego telefonu i gogli nie zmierzono.

### Jak są zrobione sale

- `web/vr/walk.js` prowadzi gracza, a `web/vr/wnetrza/` ma sale, napisy, dźwięk i gogle (`rece.js`). Pobiera się to dopiero przy pierwszym wejściu: do 7 MB razem z nastawniami, a jedna elektrownia potrzebuje tylko swoich sal.
- Sala to zwykle jedna siatka zbudowana w kodzie (`forma.js`), podzielona na kawałki, z których każdy ma wersję bliską i daleką. Naraz rysuje się sala, w której stoisz, i ta za otwartymi drzwiami.
- Światło jest wypieczone w Blenderze, osobno dla lamp zwykłych, awaryjnych i dnia: `python tools/blender/wnetrza/wypiek.py --probki 512 rbmk` (bez nazw: wszystkie sale). Mapa pasuje tylko do tej samej bryły, więc po zmianie sali trzeba ją wypiec od nowa. Bez tego konsola pokaże ostrzeżenie, a sala dostanie płaskie światło.
- Każda mapa jest wyrównana do zadanej średniej jasności całej sali. Mały, mocno oświetlony basen w wielkiej hali wychodzi wtedy biały, więc sala podaje własną średnią: `cele: { basen: 0.075 }`. Po zmianie samych `cele` wystarczy spakować wypiek jeszcze raz, bez Blendera, jeśli jest `target/wypiek/<sala>-w.npz`.
- Nocą w salach świecą tylko lampy: w halach reaktora mniej więcej połowa, w nastawni i maszynowni prawie wszystkie (`LAMPY` w `walk.js`). Jasność obrazu jest w salach stała, a nie taka jak na zewnątrz, gdzie nocą rośnie; podnosi się dopiero wtedy, gdy nocą zabraknie prądu.
- Wypiek przyciemnia też styk: tam, gdzie słup, maszyna albo szafa stoi na posadzce, a rura leży przy ścianie. Bierze to z osobnego przebiegu w `piecz.py`. Napisy i kraty światła nie zasłaniają, inaczej szablon na kadłubie turbiny robił czarny prostokąt. Zmiana samego koloru nie zmienia bryły, więc nowego wypieku nie wymaga.
- Nic nie wisi w powietrzu. `osprzet.js` ma wsporniki, stopy i zawiesia rur, stojaki przed słupami, półki pod koryta, a do tego kanały, bramę, odboje, rusztowanie, kładkę i stół warsztatowy, które dają skalę. Sala włącza na początku `f.mocno = true`: wtedy części wspólne z `czesci.js` (lampa awaryjna, gaśnica, hydrant, silnik, suwnica, wózek) same dostają podkładki, haki i koła na szynie. Bez tego zostają takie jak dawniej, więc sala, która jeszcze tego nie włączyła, nie wymaga nowego wypieku.
- Pilnuje tego `python tools/film/wisi.py [sala ...]`. Buduje salę tą samą funkcją co gra, bez wypieku, i szuka części, których nic nie łączy z posadzką, ścianą ani stropem, oraz przęseł dłuższych niż 6 m. Podaje miejsce w sali i miejsce w kodzie. `--zdjecia` maluje winowajców na czerwono (`target/wisi`), `--przenika` szuka rur przebijających cudze bryły, a `--zdaleka --tol 0.04` sprawdza kształt uproszczony na daleki widok, bo z niego znikają drobne części, a z nimi czasem liny i koła. Kończy się błędem, gdy coś wisi.
- Faktury składa `tools/blender/wnetrza/faktury.py`. Osobny arkusz `detal.webp` (kafel 0,5 m) daje farbie i betonowi ostrą strukturę z bliska. Źródła są w `web/vr/wnetrza/ZRODLA.txt`.
- `skutki.js`, `zniszczenia.js`, `wybuch.js` i `wyrwa.js` pokazują skutki awarii w sali: dziury wycina się w gotowej siatce, więc wypiek zostaje ten sam. `wstrzas.js` prowadzi wybuch w pozostałych salach: światło, drżenie, gruz, karta. `efekty.js` ma ogień, dym i kurz.
- `okno.js` fotografuje świat zza muru we wszystkie strony, a okna hali i drzwi na teren pokazują to zdjęcie. Odświeża się przy zmianie pory, burzy i świateł miasta, więc na co dzień kosztuje tyle co jedna tekstura. `wglad.js` to kabina operatora za szybą hali RBMK, `trasa.js` szuka drogi dookoła mebli.
- Sprawdza to `python tools/spacer.py`: wchodzi do RBMK, chodzi, odwiedza wszystkie miejsca, podchodzi do dalekiego przyrządu, wyłącza reaktor na pulpicie, a potem wywołuje burzę i wybuch. Z numerami robi to w innych: `python tools/spacer.py zrzuty 1 9`.

### Film ze spaceru

`python tools/film/kreci.py podglad` przechodzi trasę po PWR i zapisuje klatkę co 3 s, a `kreci.py film` robi 1920 × 1080 w 60 klatkach razem z dźwiękiem gry. Wynik leży w `target/film`: `obraz.h264` i `dzwiek.f32` (48 kHz, stereo), do złożenia programem ffmpeg. Czas w filmie idzie klatka po klatce, więc obraz jest płynny na każdym komputerze.

- `trasa.js` to scenariusz: skoki do sal, dojścia, na co patrzy kamera i napisy. Kamera omija przeszkody tak jak gracz, więc podgląd od razu pokazuje, czy nowy sprzęt nie zastawił drogi: pisze wtedy `BRAK DROGI` albo `NIE DOSZEDL`.
- `spacer_film.js` prowadzi kamerę, składa dźwięk i koduje obraz, `baza.py` stawia serwer i Chrome, a `arkusz.py` skleja klatki podglądu w jeden obraz.
- Chrome rusza tu z `--use-angle=vulkan`. Z domyślnym D3D11 najwyższa jakość na karcie NVIDIA gubi czasem obraz przy wczytywaniu.

### Wydajność spaceru

Karta zintegrowana AMD, Chrome, obraz 1280 × 720, czas całej klatki razem z czekaniem na kartę:

| Miejsce | Czas | Wywołania | Trójkąty |
|---|---|---|---|
| hale turbin | 6–10 ms | 7–8 | 110–230 tys. |
| hale reaktorów | 4–9 ms | 3–8 | 8–190 tys. |
| nastawnie | 2–6 ms | 15–26 | 20–130 tys. |
| teren | 5–11 ms | 21–25 | 100–350 tys. |

Gogle w emulatorze, dwoje oczu, 1600 × 800 na tej samej karcie, sam czas karty, poprzednia i obecna wersja mierzone na przemian:

| Miejsce | RBMK | PWR | BWR |
|---|---|---|---|
| nastawnia | 14,6 → 9,4 ms | 14,7 → 7,8 ms | 14,0 → 8,0 ms |
| hala turbin | 8,4 → 7,2 ms | 8,4 → 7,3 ms | 7,6 → 6,6 ms |
| hala reaktora | 7,2 → 5,9 ms | 9,2 → 7,5 ms | 5,9 → 5,0 ms |

Najdłuższa klatka procesora w spokoju spadła z ok. 4 do ok. 1 ms. Burza dokłada 0,1–0,2 ms. Prawdziwego Questa nikt z tym nie sprawdził. Wejście trwa 2–5 s.

#### Samodzielne gogle

Limit to 140 tys. trójkątów na oko. Licznik `?pomiar` i `renderer.info` podają oboje oczu razem, więc na oko wypada połowa. Przed zmianą spacer rysował 220–350 tys. na oko, z czego las 128 tys. zawsze, także zza ściany. Teraz (zmierzch, najgorszy z 24 kierunków w każdym miejscu, tysiące na oko):

| Miejsca | PWR przed | PWR po | RBMK przed | RBMK po |
|---|---|---|---|---|
| przy reaktorze i obiegu | 268–281 | 51–103 | 259–274 | 65–86 |
| basen i dostawa paliwa | 290–297 | 54–101 | 275–285 | 63–108 |
| maszynownia | 291–304 | 40–67 | 275–290 | 52–76 |
| na zewnątrz i na dachu | 300–350 | 94–119 | 286–338 | 103–129 |
| w chłodni | 324 | 128 | 311 | 131 |
| nastawnia (bez zmian) | 103–118 | 103–118 | 120–133 | 120–133 |

- **Sito** (`sito.js`). Budynki i obudowa to komory, a otwory w ścianach to drzwi. Z komory rysuje się ją samą i to, co widać przez otwarte drzwi. Las, teren, słupy, pomosty i ruchome części są pocięte na kawałki i odpadają poza kadrem. Obraz jest ten sam: porównanie piksel po pikselu z sitem i bez niego, w miejscach z listy, w losowych punktach podłóg, w drzwiach, po wybuchach i podczas wymiany paliwa, nie znalazło różnic.
- **Budżet makiety** to reszta z limitu po odjęciu świata, pomostów i wnętrza chłodni. W zasięgu gracza upraszcza coś tylko w chłodni: dalekie drobiazgi za ulewą i słupami.
- **Światło na raty.** Po wyjściu na dwór i po wejściu światło rozproszone liczy się od nowa. W goglach każdy kierunek jest rozłożony na pięć klatek, więc światło dochodzi do siebie w kilka sekund zamiast w jedną.
- **Ponad limit** wychodzą nadal: klatki, w których cień idzie za jadącą suwnicą (do 167 tys., co dwudziesta piąta), i wrak po wybuchu (do 163 tys. w PWR; RBMK zmierzony tylko bez limitu, 193 tys.).
- **Piksele.** Przy obrazie 4000 × 2000 klatka na RTX 5080 jest krótsza o 3–28% w budynkach i o 3–17% na zewnątrz, a przy chłodni i w niej dłuższa o 2–10%. To koszt procesora: makieta ma 1164 kawałki zamiast 626. Przy procesorze spowolnionym sześć razy daje to 0,2–1,5 ms na klatkę. Jak te liczby mają się do karty w Queście, nie wiadomo.
- **Zablokowany wątek** przy procesorze spowolnionym sześć razy, najdłuższe zadanie w śladzie przeglądarki: przy otwieraniu strony 2,4 → 0,8 s, przy wejściu na spacer 0,6 → 0,3 s. Budowa elektrowni, faktury i pomosty oddają wątek między krokami (`oddech` w `tier.js`). Wejście do nastawni zostało przy 0,4–0,5 s. `longtask` gubi najdłuższe z tych zadań, więc mierzy się je śladem (`RunTask`).

- **Skutki awarii mają osobną odmianę materiału.** Mokra posadzka, dym, para i ogień kosztowały ponad milisekundę także wtedy, gdy ich nie było. Teraz karta dostaje je dopiero w awarii (`odmiany` w `wyglad.js`).
- **Awaria nie zatrzymuje obrazu.** Shadery kompilują się w tle po wejściu do sali (`zawczasu`), a dziury i gruz powstają po 3 ms na klatkę, gdy wał przyspiesza, rośnie moc albo zbiera się wodór (`szykuj` w `wyrwa.js`). Najdłuższa klatka w goglach: wybuch RBMK 637 → 86 ms, Fukushima 599 → 72 ms, rozerwana turbina 388 → 56 ms.

Na telefonie sale mają małe faktury i mniejszy obraz, a w low-poly z arkuszy zostaje sama krata. Start strony 3D się nie zmienił: przed wejściem do środka pobiera o 12 KB więcej (`shelter.js`) i rusza w tym samym czasie. Telefon, który zgłasza mniej niż 6 GB pamięci, i komputer w najlżejszym trybie nie mają spaceru, a przycisk mówi dlaczego.

## Gogle

To dodatek: bez nich strona o nich nie wspomina. Gdy przeglądarka zgłasza gogle, w rogu pojawia się przycisk **Gogle VR**, a gdy umieją pokazać prawdziwy pokój, także **Postaw na stole**. Na telefonach tych przycisków nie ma, bo obsługa zakłada kontrolery albo dłonie.

**Podłączone do PC:**

1. Włącz Virtual Desktop i połącz gogle. W Virtual Desktop Streamer runtime OpenXR ma być ustawiony na VDXR. Zadziała też Quest Link albo SteamVR, jeżeli to one są domyślnym OpenXR.
2. Otwórz widok 3D w Chrome albo Edge, z gry albo ze strony.
3. Kliknij **Gogle VR**. Gdy przycisku nie ma, uruchom najpierw program OpenXR, a potem odśwież stronę.

**W samych goglach Quest:** otwórz w ich przeglądarce `https://bzoz.github.io/pplant-pub/vr/`. WebXR wymaga adresu https.

| Ruch | Działanie |
|---|---|
| chwyt | łapie elektrownię: przesuwa i obraca |
| chwyt oburącz | zmniejsza i powiększa, od modelu przed sobą do prawdziwej wielkości |
| spust | na elemencie pokazuje liczby, na panelu naciska |
| dotknięcie panelu palcem albo końcem kontrolera | naciska |
| żółta gałka przy elektrowni | przesuwa miejsce cięcia |
| lewa gałka kontrolera | obraca i powiększa elektrownię |
| prawa gałka kontrolera | obraca, a w przód i w tył zmienia wysokość oczu |
| A albo X | przywołuje panel |
| B albo Y | przywraca położenie |
| szczypnięcie gołą dłonią | to samo co chwyt, a krótkie to samo co spust |

Na początku stoisz na wzniesieniu przed bramą, a elektrownia ma prawdziwą wielkość. Kamera nigdy nie rusza się tu sama. Panel można złapać z bliska i przestawić.

## Jak to jest zbudowane

Strona nie potrzebuje node ani kroku pakowania. three.js r180 leży w `web/vr/lib` razem z licencją MIT.

| Plik | Rola |
|---|---|
| `src/vr.rs`, `src/bin/vr.rs` | model z gry jako osobny program wasm: lista projektów, wczytanie, krok, sterowanie, awarie, układ (JSON) i stan (jedna tablica f32). Zbiornik zrzutowy PWR nie jest elementem projektu, ale w układzie jest jak element (`quench`), a jego osiem liczb leży na końcu wspólnych (92–99). Na samym końcu tablicy, za halą paliwa, leży przepływ w kg/s: obieg reaktora i każda rura po kolei; układ podaje przy rurze miejsce (`flow`, `null` bez liczby) i wartość przy pełnej mocy (`top`) |
| `web/vr/build.js`, `parts.js`, `site.js` | elektrownia z projektu: budynki, rury, urządzenia, teren |
| `solid.js` | bryły: obrotowe, pudła, rury z łukami; wszystkie zamknięte |
| `look.js` | materiał, światło, cienie, cięcie |
| `chunks.js` | wybór kawałków elektrowni na klatkę: co widać i jak dokładnie |
| `sito.js` | samodzielne gogle: komory i drzwi, las i teren w sektorach, budżet makiety |
| `fluid.js` | woda, para, pęcherze, rdzeń, dym z chłodni |
| `havoc.js` | awarie: rozrzucone kawałki, para, ogień, stop, dziura w rurze, fala |
| `lwr.js` | bloki BWR i PWR: strop nad basenem, podpory, drugi agregat, drugi wtrysk, mijanie się rur, wybuch wodoru i jego skutki |
| `rbmk.js` | blok RBMK z płytami, walczakiem, pompą i basenem oraz to, co z niego zostaje po wybuchu |
| `world.js`, `swiat/` | otoczenie: teren, las, niebo, pory dnia, morze, kosmos |
| `sound.js`, `dzwieki/` | dźwięki awarii, własne, z `assets/dzwieki` |
| `plant.js` | przekroje i stan z modelu co klatkę |
| `xr.js`, `panel.js`, `pick.js` | gogle, panel, wskazywanie |
| `tier.js`, `forge.js` | wybór trybu, płótno i powrót po utracie obrazu |
| `climb.js` | telefon: stopnie, zapis prób, diagnoza na ekranie błędu |
| `soft.js`, `bake.js` | telefon: proste materiały i światło liczone na procesorze, w osobnym wątku |
| `wybor.js`, `styl.js`, `lowpoly/` | wybór wyglądu i wygląd low-poly (domyślny), wczytywany tylko wtedy, gdy jest wybrany |
| `stills.js`, `swiat/obrot/` | obrazy elektrowni zamiast 3D, obracane palcem |
| `diag.js`, `gauge.js` | `?diagnoza`: dane na ekranie i miernik pamięci grafiki |
| `stage.js` | scena wspólna dla strony i gry: elektrownia, świat, kamera, klatka |
| `sterownia.js`, `sterownia/` | nastawnie do chodzenia: bryły, przyrządy, okienka alarmowe, ekrany i policzone światło |
| `zgodnie.js`, `uklad.js`, `uklad-rbmk.js`, `chlodnia.js`, `komin.js`, `pomosty.js`, `otuliny.js`, `opisy.js`, `szczegoly.js`, `paliwo.js` | PWR i RBMK jak na schemacie i spacer po tym samym modelu |
| `walk.js`, `wnetrza/` | spacer: sale, chodzenie, drzwi, skutki awarii od środka, gogle w środku |
| `town.js`, `storm.js`, `shelter.js` | miasto za rzeką z prądem albo bez, burza (wczytywana dopiero, gdy nadchodzi), wyposażenie obudowy |
| `main.js`, `words.js` | strona do oglądania, angielskie napisy |
| `web/bryla.js`, `live.js` | świat 3D w samej grze: wczytanie przy pierwszym wejściu, stan z gry, kamera, zwalnianie karty |
| `desk.js` | tablet z grą w goglach |
| `src/bridge.rs`, `src/app/deep.rs`, `src/glass.rs` | przełącznik, wiadomości między grą a stroną i przezroczyste płótno gry nad światem |
| `camera.js` | gotowe ujęcia, przeloty, odjazd po wybuchu i granice kamery na ekranie |
| `src/app/solid.rs` | przycisk w programie na PC: zapisuje rysunek do `widok-3d.txt` i podaje adres strony |
| `src/serve.rs`, `build.rs` | strona wbudowana w program na PC i serwer, który ją podaje |

- **Z rysunku w bryłę.** Projekt jest przekrojem. Naczynia obracają się wokół osi, budynki dostają głębokość, a rury biegną w płaszczyźnie rysunku. Nie ma gotowych modeli, więc działa każdy projekt gracza, także z rozgałęzieniami rur.
- **Jedna symulacja.** W grze nie ma drugiego modelu. Co klatkę gra podaje stronie ten sam stan (`View` z `src/vr.rs`), a strona oddaje rzut kamery, więc plakietki i podpisy z gry leżą na elementach w 3D. Płótno gry jest wtedy przezroczyste, a świat rysuje się pod nim, w tej samej klatce.
- **Pola stanu.** Kolejność liczb w stanie opisuje początek `src/vr.rs`; nowe dochodzą tylko na końcu. Od 77 są to: deszcz w obudowie, woda w misie, woda z dachu, przyczyna i chwila rozerwania turbiny, drgania wału, praca na wyspie, część miasta z prądem, dawka w obudowie i na zewnątrz, wodór z generatora i siła burzy (88).
- **Dwa widoki, jedna karta.** Ukryty widok niczego nie rysuje. Świat czeka gotowy 5 minut i potem oddaje pamięć. Na telefonie z `?razem` czeka 20 s, a gdy gra włącza widok realistyczny, oddaje ją od razu; przy wejściu w 3D robi to widok realistyczny. Każdy widok ma własne płótno i sam wraca po utracie obrazu. Na telefonie świat w grze wstaje stopniami, tak jak na osobnej stronie, a gdy gracz jest w 2D, stopnie czekają.
- **Dwie karty przeglądarki na telefonie.** Strona, która wchodzi na ekran, mówi o tym drugiej (`BroadcastChannel`), a schowana zwalnia swój kontekst: gra całe urządzenie WebGPU albo płótno WebGL, a świat 3D wszystko. To zwykłe oddanie, nie awaria, więc nie liczy się do blokady.
- **Słaby zasięg.** Gdy przy pierwszym wejściu w 3D zgubi się plik z kodem, gra próbuje jeszcze dwa razy, a potem zostaje w 2D i mówi dlaczego.
- **Bez karty.** `src/soft.rs` rysuje te same kształty schematu na procesorze, najwyżej 700 tys. punktów na klatkę, i kładzie je na zwykłym płótnie 2D, którego przeglądarka nie odbiera. Na komputerze daje to ok. 45 klatek na sekundę, a przy procesorze spowolnionym pięć razy ok. 16. Rusza po 0,7 s bez karty, więc krótka utrata obrazu niczego nie zmienia.
- **Cięcie.** Każda grupa (ściany, obudowa, zbiornik, urządzenia, rury) ma własną płaszczyznę. Bryły są zamknięte, więc przez cięcie widać tylko ich tylne ścianki. Shader maluje je jako płaskie czoło: beton jasno, stal na czerwono. Trójkąty odcina karta (`gl_ClipDistance`), a gdy tego nie umie, shader. Strona sama to sprawdza.
- **Obrys.** Bryły na siebie zachodzą, na przykład rura w ścianie. Gdy cięcie stanie, raz liczy się tekstura, która mówi, gdzie w płaszczyźnie jest materiał, a gdzie stal. Dzięki niej czoła są czyste. Gdy po wybuchu coś leci, nikt jej nie czyta, a po upadku liczy się od nowa razem z cieniem przesuniętych części.
- **Program na PC.** Strona to zwykłe pliki, a przeglądarka nie wczyta modułów i wasm prosto z dysku. Dlatego gra podaje je sama, przez mały serwer z biblioteki standardowej Rusta. Rusza dopiero po kliknięciu, zajmuje wolny port na 127.0.0.1 i znika razem z grą. Oddaje tylko pliki z listy i zapisy, które strona umie pokazać, wyłącznie do odczytu. Żądania z obcym nagłówkiem `Host` odrzuca, więc inna strona w tej samej przeglądarce nie przeczyta zapisów.
- **Światło.** Jedna mapa cienia (4096² na komputerze, 2048² w goglach), liczona tylko wtedy, gdy przesuwa się cięcie albo lecą odłamki. Światło rozproszone wypieka się po kilka kierunków na klatkę i zostaje w wierzchołkach. Światło latarni jest policzone raz, na mapie placu. Cień, obrys i wypiek nigdy nie trafiają do jednej klatki.
- **Szybkość.** Nieruchoma część elektrowni to jedna siatka podzielona na ok. 480 kawałków. Każdy ma wersję bliską i daleką, a drobiazgi osobno. Co klatkę wybiera się te, które widać, i rysuje jednym wywołaniem (`WEBGL_multi_draw`). Gdy suma przekracza limit na oko (140 tys. w goglach), najpierw upraszcza się to, co najdalej.
- **Awarie** biorą wszystko z modelu: chwilę wybuchu, miejsce i kierunek dziury, ilość stopu, mgłę, wodę, prąd. Strona liczy tylko obraz. Tor każdego kawałka jest zapisany przy budowie elektrowni, więc wybuch nie kosztuje procesora.
- **Nowe urządzenia.** Element, którego widok jeszcze nie zna, dostaje kształt płaszcza z rurkami w swoim rozmiarze, a nazwę bierze z gry. Hala sama wydłuża się do tego, co stoi na wale.

## Wydajność

### Z terenem (RBMK, najcięższy z powodu wybuchu)

Gogle w emulatorze IWER, dwoje oczu razem, wszystko na zintegrowanej karcie AMD Radeon:

| | przed terenem | teraz |
|---|---|---|
| trójkąty w spokoju, BWR / RBMK | 200 / 203 tys. | 323 / 316 tys. |
| trójkąty w wybuchu RBMK, najwięcej | 329 tys. | 440 tys. |
| wywołania w spokoju, BWR / RBMK | 36 / 36 | 48 / 54 |
| klatka w spokoju, BWR | 11,6–13,5 ms | 15,8–16,4 ms |
| klatka w spokoju, RBMK | 13,0 ms | 16,9–18,6 ms |

Ekran 1920×1080, ta sama karta, pełna rozdzielczość, z czekaniem na kartę po każdej klatce:

| RBMK | przed terenem | teraz |
|---|---|---|
| spokój, dzień | 11,5 ms | 19–25 ms |
| spokój, noc | nie było nocy | ok. 2 ms więcej niż w dzień |
| wybuch | 13,3 ms (BWR) | 26–38 ms |

Blok RBMK z rurkami, walczakiem i basenem, dodany po tych pomiarach, to ok. 5% trójkątów więcej. Klatka w najspokojniejszych pomiarach wydłużyła się o 1–1,5 ms, czyli mniej, niż wahają się same pomiary.

Bloki BWR i PWR z podporami, drugim agregatem i nowym wybuchem, zmierzone przed zmianą i po niej tuż po sobie (1920×1080, pełna rozdzielczość):

| | przedtem | teraz |
|---|---|---|
| spokój, BWR | 23 ms | 23 ms |
| wybuch wodoru, BWR | 29 ms | 38–39 ms |
| ruiny, BWR | 31 ms | 39–40 ms |
| trójkąty w spokoju, BWR / PWR | 196 / 195 tys. | 204 / 197 tys. |
| pamięć grafiki na telefonie, najwięcej, BWR i PWR / duży BWR | 12 / 15 MB | 13 / 16 MB |

RBMK ma w ruinach 38 ms, więc trzy wielkie wybuchy kosztują teraz tyle samo. Najdroższe są nie płyty i nie czarny słup, tylko jasna fala i kurz, bo zasłaniają cały obraz: lepiej mało gęstych kłębów niż dużo rzadkich.

Dlatego strona na ekranie sama dobiera rozdzielczość obrazu (1, 0,85, 0,72 albo 0,6). Na tej karcie wychodzi przy tym 50–60 kl/s w spokoju, 36–37 kl/s w najgorszej sekundzie drugiego wybuchu, przez następne kilkanaście sekund 40–50 i potem ok. 54. Na RTX 5080 jest 60 kl/s przy pełnej rozdzielczości. W goglach rozdzielczość się nie zmienia, za to jest mniej drzew i cząstek i nie ma błysku ani wstrząsu.

### Sama elektrownia, pomiary sprzed terenu

Licznik na pierwszym zrzucie pokazywał 675 tys. trójkątów, a tabela 455 tys. Obie liczby były prawdziwe. Tabela podawała sam obraz dla dwojga oczu, a po każdej zmianie przekroju dochodziła jeszcze cała elektrownia w mapie cienia (220 tys.). Teraz liczy się wszystko razem.

Zmierzone w emulatorze gogli, dwoje oczu razem z panelem, kartą, kontrolerami i cieniem:

| Trójkąty (tys.) | BWR | PWR | RBMK | duży BWR |
|---|---|---|---|---|
| cały widok, spokój | 177 | 186 | 179 | 210 |
| zmiana albo przesuwanie przekroju, najwięcej | 286 | 282 | 285 | 331 |
| głowa 15–45 cm od urządzeń, najwięcej | 309 | 332 | 302 | 359 |
| z bliska i zmiana przekroju, najwięcej | 235 | 242 | 261 | 345 |
| wybuch, najwięcej | 314 | 304 | 329 | 377* |

\* Duży BWR sam nie wybucha, więc do tego pomiaru zabrano mu filtr.

Wywołań jest najwyżej 50, a w czasie awarii do 55. Przy elektrowni powiększonej 2,5–20 razy, z głową w środku, wyszło najwyżej 310 tys., a w dużym BWR 375 tys.

Czas klatki w Chrome na zintegrowanej karcie AMD Radeon, 1920×1080, z czekaniem na kartę po każdej klatce:

| BWR, ms | mediana | najgorsza |
|---|---|---|
| spokój | 10,9 | 12,2 |
| zmiana przekroju | 12,5 | 14,1 |
| wybuch | 13,3 | 16,9 |
| ruiny przy 600× | 13,6 | 15,4 |

Duży BWR: spokój 10,5 ms, zmiana przekroju 12,4 ms, najgorsza klatka awarii 22,7 ms. Bez tego czekania klatka trwa 8,7 ms. We wszystkich awariach BWR i PWR żadna klatka nie przekroczyła 22 ms.

Sama elektrownia, jak w AR, powinna na Queście 3 utrzymać 72 kl/s. To szacunek, a nie pomiar. Z terenem klatka w goglach kosztuje o 20–45% więcej, więc zapas jest mniejszy i 72 kl/s w wybuchu nie jest pewne. Pomaga dopisek `&ostrosc=0.8`. Jego procesor jest wolniejszy, więc tempo 600× będzie tam w rzeczywistości mniejsze.

### Słabsza karta w komputerze

| | pełny | lekki | najlżejszy |
|---|---|---|---|
| kiedy | komputer, gogle | słaba karta, do 4 GB pamięci | po utracie obrazu albo gdy liczy procesor |
| pamięć grafiki, RBMK na ekranie telefonu | 457 MB | 121 MB | 53 MB |
| obrazki do pobrania | 3,9 MB | 1,9 MB | 1,9 MB |
| mapa cienia | 4096² | 1536² | 1024² |
| kierunki światła rozproszonego, ile naraz | 72, 72 | 24, 3 | 14, 1 |
| drzewa | 24 tys. | 11 tys. | 4,4 tys. |
| cząstki, najwięcej | 2600 | 1100 | 600 |
| rozdzielczość, najwięcej | 2× | 1,5× | 1,25×, bez wygładzania |

Gdy przeglądarka zgubi obraz, strona zakłada nowe płótno w lżejszym trybie, a stan elektrowni, przekroje i ujęcie zostają. Pamięta ten tryb przez miesiąc. Najpierw czeka 2,5 s, bo komputer sam przenosi obraz między kartami, na przykład przy podłączaniu gogli.

### Telefon

Na prawdziwym telefonie (Samsung, Chrome) nie zadziałał ani pełny świat, ani tryb lekki. Chrome zablokował na stronie grafikę 3D, a w emulacji na komputerze wszystko działało. Dlatego telefon ma osobną drogę: zaczyna od prostej bryły i dokłada po jednym stopniu.

| Stopień | Co dochodzi |
|---|---|
| `bryla` | niebo, ziemia i elektrownia w przekroju, bez obrazków i cieni |
| `ruch` | wirniki, kawałki po wybuchu |
| `faktury` | beton, blacha i stal z jednego małego obrazka; w low-poly plamy farby, fugi i rdza, bez pobierania |
| `teren` | zdjęcie nieba, trawa, drogi; w low-poly bez zdjęć, tylko z planem dróg |
| `plyny` | woda i para w rurach, rdzeń |
| `okolica` | rzeka, las, płot, linie |
| `cienie` | mapa cienia 1024² |
| `dym` | para z chłodni, ogień i dym awarii |
| `ostrosc` | rozdzielczość do 2× |

- **Zapis prób.** Przed każdą kompilacją, wysłaniem obrazka i pierwszym rysowaniem strona zapisuje w pamięci przeglądarki, co zaczyna. Gdy obraz zginie, wyłącza ten stopień i wstaje bez niego. Tak samo, gdy padnie cała karta przeglądarki. Zakaz trwa dzień, a po drugiej awarii 30 dni. Kasuje go nowa wersja Chrome albo zmiana `VERSION` w `climb.js`.
- **Tempo.** Nowy stopień musi przeżyć 3 s. Po utracie obrazu przez 130 s nie rusza nic nowego, bo druga utrata w ciągu dwóch minut oznacza blokadę. Znane stopnie wracają od razu, całość w ok. 6 s. Za pierwszym razem trwa to ok. 37 s, ale obraz jest po 1–1,5 s.
- **Gdy padnie nawet bryła**, strona próbuje jej jeszcze raz w mniejszym obrazie i z trzecią częścią trójkątów (`mini`). Potem zostają obrazy.
- **Obrazy zamiast 3D.** 24 zdjęcia BWR w przekroju, obracane palcem, z wyjaśnieniem i przyciskami „Spróbuj ponownie” i „Otwórz grę 2D”. Pod spodem jest drobny druk: karta, ostatni krok, utraty, wyłączone stopnie i czasy. Zwykły zrzut wystarczy, nic nie jest wysyłane. To samo pokazuje `?diagnoza`.
- **Czego telefon nie robi.** Karta nie liczy światła: niebo, słońce i lampy liczy procesor w osobnym wątku (ok. 0,25 s na komputerze). Nie ma celów rysowania float, wygładzania MSAA, `gl_ClipDistance`, `multi_draw`, generowania mipmap na karcie ani dużych shaderów z fakturami. Bufory wierzchołków mają zapas na końcu, bo sterownik Xclipse źle czyta ich koniec.

Na końcu telefon ma w zwykłym wyglądzie ok. 75 MB pamięci grafiki, z czego bryła 19 MB, 34 programy i najwyżej 230 wywołań na klatkę. W low-poly, czyli bez dopisku, ma ok. 30 MB, a w spacerze po modelu ok. 40 MB, bo nie wczytuje faktur ani zdjęć. Szczegóły w [styl-lowpoly.md](styl-lowpoly.md#telefon-i-gogle).

#### Co mówią źródła

- **Blokada.** Chrome wyłącza 3D stronie po więcej niż jednej utracie w ciągu dwóch minut, a wszystkim stronom po więcej niż dwóch. Gra 2D i widok 3D mają wspólny licznik, bo leżą w tej samej domenie. [gpu_data_manager_impl_private.cc](https://chromium.googlesource.com/chromium/src/+/main/content/browser/gpu/gpu_data_manager_impl_private.cc)
- **Odświeżenie ręką** zdejmuje blokadę od razu, a `location.reload()` nie. [web_contents_impl.cc](https://chromium.googlesource.com/chromium/src/+/main/content/browser/web_contents/web_contents_impl.cc), [test Chromium](https://chromium.googlesource.com/chromium/src/+/main/content/test/gpu/gpu_tests/context_lost_integration_test.py). U nas potwierdzone na komputerze.
- **WebGPU nie pomoże**, bo sprawdza tę samą blokadę. [gpu.cc](https://chromium.googlesource.com/chromium/src/+/main/third_party/blink/renderer/modules/webgpu/gpu.cc)
- **Android** zabija proces grafiki, który nie odpowiada przez 15 s. [gpu_watchdog_timeout.h](https://chromium.googlesource.com/chromium/src/+/main/gpu/ipc/common/gpu_watchdog_timeout.h) Sterownik może przerwać długą pracę wcześniej.
- **Jedna utrata może się tam liczyć podwójnie**, bo na części kart Chrome po utracie kończy cały proces grafiki. To wniosek z kodu, niepotwierdzony. [gpu_driver_bug_list.json](https://chromium.googlesource.com/chromium/src/+/main/gpu/config/gpu_driver_bug_list.json), [gpu_process_host.cc](https://chromium.googlesource.com/chromium/src/+/main/content/browser/gpu/gpu_process_host.cc)
- **Błędy sterowników** z tej samej listy: indeksowanie wektorów zmienną i pętle w shaderach (Adreno), `generateMipmap` i cele rysowania (Mali), MSAA. Do tego [koniec bufora wierzchołków na Xclipse z Androidem 15](https://bugzilla.mozilla.org/show_bug.cgi?id=1983036).
- **Jak robią to inni.** [MDN](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/WebGL_best_practices): kompilować równolegle, pilnować pamięci, zmniejszać obraz. [PlayCanvas](https://developer.playcanvas.com/user-manual/optimization/guidelines/): 100–200 wywołań na słabym telefonie, a nieruchome światło policzyć wcześniej.
- **Podobne kłopoty na Samsungach:** [three.js](https://discourse.threejs.org/t/how-to-fix-context-lost-android-iphone-ios/56829), [Samsung, Android 12](https://forum.developer.samsung.com/t/browser-does-not-run-some-webgl2-content-on-android-12-devices/18866), [S25](https://forum.needle.tools/t/button-click-causes-gpu-crash-in-ar-mode-samsung-galaxy-s25/2840). Takiego samego przypadku jak nasz nie znaleźliśmy.

**Najbardziej prawdopodobna przyczyna:** przy starcie karta dostawała naraz liczenie światła z milionami wierzchołków i wiele dużych shaderów. Po pierwszej utracie strona od razu próbowała znowu, a druga utrata dała blokadę. Bez telefonu to przypuszczenie. Rozstrzygnie je drobny druk z ekranu błędu.

#### Jak sprawdzono telefon

W Chrome udającym telefon (360×780 ×3, zintegrowana karta AMD), z włączoną blokadą stron: prawdziwe zabicie procesu grafiki na każdym z dziewięciu stopni, dwa zabicia z rzędu i prawdziwa blokada, powrót po 124 s i po odświeżeniu, padnięcie także `mini`, awaria całej strony, utrata w tle, brak obrazka z sieci, wszystkie elektrownie, pory dnia, wybuch RBMK, granice słabego telefonu (tekstura 4096, 16 tekstur w shaderze, bez rozszerzeń float) i rysowanie procesorem. Za każdym razem odpadał tylko winny stopień i nie było pętli. Komputer dostaje te same shadery co przedtem, a zrzuty różnią się od starych tyle, co dwa stare między sobą.

**Prawdziwego telefonu nadal nikt z tą wersją nie sprawdził.** Emulacja nie ma sterownika Adreno, Mali ani Xclipse, więc nie dowodzi, że widok tam ruszy.

## Założenia

- Skala budynków wynika z projektu, a drzewa, auta, płot i ludzie na dworze mają prawdziwe wymiary. W AR elektrownia ma najwyżej 1,28 m szerokości i swoją podstawę z trawą.
- Las, niebo i materiały są ze zdjęć i modeli Poly Haven na licencji CC0. Spis jest w `web/vr/swiat/ZRODLA.txt`, a skrypty w `tools/swiat`.
- Czoło stali jest czerwone, a betonu jasne, jak w muzealnych przekrojach.
- Barwy wody i pary są te same co w grze: niebieska zimna, czerwona gorąca.
- Ludzie, samochody, drzewa, stropy, słupy i schody to dekoracja. Nie ma ich w projekcie i nie mają liczb.
- Elektrownia startuje w normalnej pracy. Czas płynie 1×, 10×, 60× albo 600×, można go też zatrzymać.
- „Topi się rdzeń” zaczyna w PWR od pęknięcia rury, a wodór spala się bez szkody, bo duża obudowa wytrzymuje. Kopułę PWR rozrywa scenariusz Fukushima. W małym reaktorze testowym model nie topi rdzenia, więc nie ma tam tego przycisku.
- W CANDU rdzeń się odsłania i grzeje, ale przez pierwsze 4 godziny się nie topi. Tak liczy model.
- Three Mile Island, Fukushima, noc w Czarnobylu i „Wyłącz wszystko” zaczynają elektrownię od początku.
- Kawałki, które spadły przed elektrownię, widać także przy włączonym przekroju.
- Przy braku prądu gasną okna i lampy w halach. W AR przygasa też światło nad elektrownią.
- Na telefonach nie ma przycisków VR i AR, bo obsługa zakłada gogle.
- Okręt i statek są prostsze od elektrowni lądowych.
- Spacer: rysunek projektu jest przekrojem i nie ma wymiarów wnętrz. Hale mają więc typowe wymiary dla danego reaktora i jego mocy, a nie wymiary z rysunku. Korytarz między nimi jest umowny, ale kolejność i strony są z rysunku.
- Turbina w środku ma obudowę, jak prawdziwa. Obraca się wał między jej częściami, a łopatki widać na zapasowym wirniku, który stoi obok.
- W kopule pracującego PWR i przy czole CANDU człowiek nie może stać. W grze może.
- Zniszczone wnętrza są uproszczone. Dziury, pożar i gruz widać w hali turbin i, przez pierwsze sekundy, w hali reaktora. Potem hala jest zamknięta, a ruinę ogląda się z terenu.
- Miasto stoi na wzgórzu za rzeką, żeby było je widać z okien hali. Zdjęcie za oknem nie ma paralaksy: ustawione jest dla oczu w środku hali.
- W widoku na stronie „Praca na własne potrzeby” zawsze przychodzi z burzą i nocą. W grze burza jest tylko na dyżurze, na którym zapowiada ją meldunek.
- „Wyposażenie obudowy” jest na stronie wyłączone, bo gotowe projekty z gry go nie mają. Własny projekt pokazuje to, co gracz wybrał.
- Misę pod reaktorem PWR widać przez okno z kratą. Prawdziwy blok takiego okna nie ma.
- Na stronie otwartej z dyżuru jest ta sama pora dnia, ale osobna symulacja. Mówi o tym napis pod listą elektrowni.
- Układy sal są wzorowane na zdjęciach z sieci, ale żadne zdjęcie, model ani znak firmy nie trafił do gry.
- Osuszacz leży w poprzek wału, żeby jego przekrój zgadzał się z rysunkiem. Prawdziwe stoją zwykle wzdłuż turbiny.
- Ciśnienie między turbinami to 15% ciśnienia przed pierwszą, jak w modelu, i spada razem z przepływem pary.

## Jak to sprawdzono

Testami modelu (`vr::`), zrzutami i skryptami w Chrome bez okna oraz w emulatorze gogli IWER. Emulator jest tylko w testach i nie trafia na stronę. Przeszły: wejście do VR i AR, chwyt jedną i dwiema rękami, panel promieniem i palcem, karta z liczbami, gałka cięcia, gołe dłonie, przywracanie położenia i obraz stereo. Każda awaria w każdej gotowej elektrowni przeszła bez błędów, a SCRAM, awarie i „Od nowa” działają myszą, na telefonie i promieniem w goglach. Pomiar klatka po klatce potwierdził, że podczas wybuchu kamera i panel stoją, a średnia jasność obrazu rośnie najwyżej o 1,5% na klatkę. Elektrownia drga przy tym o ok. 6 cm, ale oczy gracza nie. Także: wszystkie gotowe projekty, zły plik, rura z odnogą i chwilowa utrata karty graficznej, która zdarza się, gdy przeglądarka przenosi obraz na kartę połączoną z goglami.

Droga z gry: na komputerze i na telefonie (stojącym i leżącym) usunięto turbinę, nie zapisano projektu i otwarto widok. Pokazał ten rysunek bez turbiny i z listą braków, a po cofnięciu ten sam rysunek z turbiną, już pracujący. Każdą gotową elektrownię otwarto też bez kolejnych elementów i bez rur, razem 334 rysunki, bez błędu. Serwer z programu na PC oddał co do bajta wszystkie pliki strony, a odrzucił obce ścieżki, wyjście przez `..`, zły `Host` i zapis.

Przełącznik w grze, w Chrome: 20 razy tam i z powrotem na komputerze i w emulacji telefonu bez przyrostu pamięci karty i strony i bez utraty stanu, noc w Czarnobylu zaczęta w 2D i oglądana w 3D, dyżur ze SCRAM, lekcje, utrata obrazu jednego i obu widoków, prawdziwe zabicie procesu grafiki raz i dwa razy, w grze i na stronie obok, a w emulatorze gogli tablet, SCRAM na nim, przekroje i powrót.

Spacer: w Chrome bez okna wejście, chodzenie, ściany, drzwi i każde miejsce z listy we wszystkich gotowych elektrowniach, awarie oglądane od środka, AZ-5 dwoma kliknięciami, przeciąganie i stuknięcie w emulacji telefonu, a w emulatorze gogli teleport, płynny ruch, obrót, winieta, skok z tablicy, AZ-5 palcem i tablet z grą obok. Wybuch z nastawni, z korytarza i z obu hal, burza z terenu i z hali turbin, oba pulpity i podejście do przyrządu w każdym rodzaju nastawni. W goglach kamera stoi podczas wybuchu, a jasność obrazu w burzy zmienia się najwyżej o 0,6% na klatkę. Światło, faktury i napisy oceniono na zrzutach.

**Nie sprawdzono w działaniu:** samego kliknięcia w oknie programu na PC, macOS i Linuksa, przeglądarek Safari i Firefox ani prawdziwego telefonu.

**Bez prawdziwych gogli nie dało się sprawdzić:**

- prawdziwej liczby klatek na Queście i przez Virtual Desktop, także podczas wybuchu,
- czy awarie są w soczewkach wygodne dla oczu,
- wskazywania prawdziwego stołu w AR (emulator tego nie ma),
- śledzenia prawdziwych dłoni i wygody chwytu,
- czytelności panelu i wielkości napisów w soczewkach,
- przezroczystości w AR na prawdziwym obrazie z kamer.

Pierwsza próba w goglach: wejdź z `?pomiar`, przejrzyj przekroje, powiększ elektrownię oburącz i zobacz liczbę klatek na dole panelu. Gdy spada poniżej 72, dopisz `&ostrosc=0.8`.
