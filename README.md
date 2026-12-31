# Elektrownia

Symulator elektrowni atomowej w przekroju. Rysujesz ją jak w prostym CAD, uruchamiasz i patrzysz, jak pracuje. Albo co się dzieje, gdy coś pęknie.

*A nuclear power plant you draw like a blueprint, start, and watch in cross-section. English is built in: press L.*

## Uruchomienie

**Bez instalowania:** [zagraj w przeglądarce](https://bzoz.github.io/pplant-pub/), także na telefonie. Projekty zapisują się w pamięci przeglądarki. Widok realistyczny wymaga przeglądarki z WebGPU, schemat działa wszędzie. Gdyby obraz był pusty, dopisz `?gl` na końcu adresu.

*Play it in the browser, on a phone too: https://bzoz.github.io/pplant-pub/*

**Widok 3D:** przełącznik 2D | 3D | VR w grze na stronie pokazuje tę samą elektrownię w prawdziwym terenie, w całości albo w przekroju, także w czasie dyżuru i awarii. Na telefonie przycisk 3D otwiera twój rysunek na osobnej stronie. Program na PC otwiera twój rysunek w 3D w przeglądarce, bez internetu. Można też [obejrzeć gotowe elektrownie](https://bzoz.github.io/pplant-pub/vr/) bez gry. Obsługę, a także gogle VR, opisuje [docs/vr.md](docs/vr.md).

*3D view: in the web game, a 2D | 3D | VR switch shows the same plant in real terrain, whole or cut open, also during shifts and accidents. On a phone, the 3D button opens your drawing on a separate page. Ready-made plants: https://bzoz.github.io/pplant-pub/vr/*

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

Najlepiej od **samouczka** na ekranie startowym. Dziewięćdziesiąt pięć krótkich lekcji podświetla, co kliknąć, i od razu pokazuje skutek. Są w czternastu rozdziałach:

- **Od czajnika do prądu**: zaczynasz od magicznego źródła ciepła, a kończysz na całej elektrowni i rozruchu od zera.
- **Części elektrowni**: obudowa bezpieczeństwa, generator i sieć, zawory, zasilanie awaryjne, pompy, zapasowa pompa, próby awarii, próba przechodzona samodzielnie i własne reguły automatyki.
- **Rodzaje reaktorów**: PWR i bor, CANDU, okręt podwodny, reaktor z kulami i mała elektrownia wojskowa SL-1.
- **Budowa reaktorów**: rura, która odchodzi od innej rury, stabilizator ciśnienia, wytwornica i zapas wody, a potem CANDU, okręt podwodny, reaktor z kul i RBMK.
- **Większa elektrownia**: 2000 MW z BWR, 1600 MW z PWR, dwa małe reaktory z kulami zamiast jednego wielkiego, a do tego podgrzewacz wody i turbina niskoprężna, które z tego samego ciepła robią więcej prądu.
- **Paliwo**: ksenon, zużycie paliwa, koszulki i wzbogacenie, wymiana paliwa w BWR i PWR, basen i wypadek krytyczny.
- **Wycieki**: dziura w basenie, pęknięta rura parowa, zasilająca i rurka wytwornicy, duży wyciek, CANDU bez wody w rurach i RBMK bez obudowy.
- **Awarie**: po czym poznać awarię i co zrobić po kolei. Ratowanie rdzenia, skraplacz bez próżni, pęknięta rura chłodząca i za turbiną, PWR bez prądu, stopiony rdzeń, wyciek na okręcie, woda z podgrzewacza, która niszczy turbinę, i łopatki starte przez krople.
- **Pręty**: wyrwany pręt w PWR, BWR, CANDU i HTR, a na okręcie jeszcze pęknięta rurka.
- **Wtrysk i pompy**: zepsuta pompa wtrysku awaryjnego, pompa, która wciąga parę zamiast wody, oraz zapas wody, który się kończy, i woda z dna obudowy.
- **Praca dla miasta**: pierwsze zlecenie z ceną i odbiorem, większe z surowszymi próbami, noc, w której miasto prawie nie chce prądu, moc BWR zmieniana prętami albo przepływem wody, ćwiczenia przed dyżurem, dyżury przy kulach, przy PWR i w CANDU oraz naprawa jednego z dwóch bloków w porze, gdy miasto obejdzie się bez niego.
- **Programowanie**: pierwszy program w Pythonie, potem program, który prowadzi moc za miastem, pilnuje skraplacza, rozpoznaje usterki i wzywa ekipę. Na końcu program z pamięcią zostaje sam na całą noc.
- **Wielkie wypadki**: Three Mile Island, Fukushima, ta sama awaria w dwóch elektrowniach, wybuch wodoru, Czarnobyl oraz brak prądu w RBMK i na okręcie.
- **Kosmos**: silnik jądrowy statku. Uruchamiasz go, składasz z części, a potem psuje się turbopompa, zacina się bęben i zawór, ucieka wodór i pęka za szybko grzane paliwo.

Trzy lekcje to **warsztaty**: budujesz tylko jeden element, a resztą zajmuje się magia. W warsztacie rdzenia widać, ile neutronów dodają i zabierają pręty, para, temperatura wody, wielkość rdzenia i paliwo. W warsztacie wytwornicy sprawdzasz, ile ciepła przejdzie przez wymiennik. W warsztacie sprawności wyciskasz z tego samego ciepła jak najwięcej prądu. Liczby dają te same wzory, co w całej grze.

Przycisk Wstecz pozwala przeczytać jeszcze raz poprzednie kroki. Potem weź pustą kartkę albo gotowy projekt:

| Projekt | Co pokazuje |
|---|---|
| Reaktor szkolny w basenie | Skok mocy gaśnie sam, bo gorące paliwo hamuje reakcję. |
| Mała elektrownia wojskowa (SL-1) | Przy wyłączonym automacie wyrwany pręt podrywa pokrywę, jak w SL-1 w 1961 roku. |
| BWR | Elektrownia o mocy 1385 MW: para, turbina, skraplacz i chłodnia. Można powtórzyć awarię z Fukushimy i spróbować uratować rdzeń po tsunami. |
| PWR | Najczęstszy typ na świecie. Woda w reaktorze nie wrze, a parę robi wytwornica. Można powtórzyć awarię z Three Mile Island i spróbować ją zatrzymać. |
| RBMK | Suchy grafit z rurami, walczak, pompa obok reaktora i brak obudowy. Dlaczego przycisk awaryjny w Czarnobylu wywołał wybuch. |
| CANDU, ciężka woda | Reaktor na uran bez wzbogacania. Wymienia paliwo w czasie pracy, a po awarii ratuje go zimna woda wokół rur. |
| Okręt podwodny | Jak zmieścić reaktor w kadłubie, chłodzić go morzem i płynąć cicho. |
| HTR, reaktor z kulami | Reaktor, który po wyłączeniu wszystkiego sam stygnie. |
| Silnik jądrowy statku | Reaktor, który zamiast prądu daje ciąg. Trzeba go chłodzić wodorem także po wyłączeniu. |

Przycisk **Rozruch** zaczyna od zimnego, wyłączonego reaktora i prowadzi krok po kroku do pełnej mocy. Można to zostawić automatowi albo samemu wyciągać pręty.

Po SCRAM można skasować blokadę i spróbować wrócić do pracy. RBMK po kilku godzinach postoju nie ruszy: ksenon pochłania za dużo neutronów.

Naczynie możesz zbudować ze ścian: dno i dwa boki trzymają wodę, a czwarta ściana u góry robi z niego szczelny zbiornik. Pozostałe elementy rysujesz, przeciągając od rogu do rogu. Każdy projekt można przerobić: przesuwać, powiększać, wstawiać pompy i zawory, przepinać rury. Rozmiar ma znaczenie: większy rdzeń daje więcej mocy, a mniejszy skraplacz gorzej trzyma próżnię.

Rury mogą się rozdzielać i łączyć. Zacznij albo skończ rurę na innej rurze, a powstanie tam **rozgałęzienie**. Tak poprowadzisz obejście turbiny od rury parowej, zza zaworu, jak w prawdziwej elektrowni, albo dostawisz drugą pompę obok pierwszej. Gra nie pozwoli połączyć rur, w których płynie co innego.

**Podgrzewacz wody** postaw na rurze ze skraplacza do reaktora: sam się w nią wepnie. Potem poprowadź do niego parę z upustu, czyli z przyłącza w połowie turbiny. BWR robi z nim 1405 zamiast 1385 MW z tego samego paliwa.

**Turbinę niskoprężną** upuść przy końcu turbiny: wskoczy na wał, generator się odsunie, a rury przepną się same. Osuszacz zabiera parze krople wody, zanim zahamują drugie łopatki, więc BWR daje 1441 zamiast 1385 MW, a razem z podgrzewaczem 1459 MW. Obie turbiny przepuszczają do 1,7 raza więcej pary niż sama pierwsza. Bez tych części zlecenia na 1500, 1600 i 2000 MW nie mieszczą się w budżecie, a w mniejszych nie są potrzebne.

Karta **Rdzeń** w czasie pracy pokazuje przekrój paliwa: gdzie jest moc, temperatura, para i ksenon oraz jak głęboko siedzi każdy pręt. W PWR bez automatu sterujesz też borem w wodzie.

## Paliwo

Zaznacz rdzeń w projekcie i ustaw **wzbogacenie**. Słabe paliwo nie utrzyma pełnej mocy, a okrętowe pracuje dziesiątki lat i nie boi się ksenonu, ale gorzej hamuje, gdy się rozgrzeje. RBMK z paliwem 2,4% przetrwa noc, która zniszczyła Czarnobyl.

Tam też wybierasz **koszulki**, czyli rurki, w których siedzi paliwo. Cyrkon nie przeszkadza neutronom, ale w wypadku płonie i robi wodór. Stal zabiera neutrony, więc wymaga mocniejszego paliwa. Ceramika jest najbezpieczniejsza i kosztuje 150 mln zł z budżetu na zabezpieczenia. W RBMK możesz jeszcze zdjąć z prętów **grafitowe końcówki** i powtórzyć noc w Czarnobylu.

W czasie pracy otwórz kartę **Rdzeń** i zakładkę **Zużycie**. Przycisk **Miesiąc pracy** przeskakuje trzydzieści dób. Gdy paliwo się kończy, trzeba je wymienić:

- **RBMK i CANDU** robią to w czasie pracy. Kliknij kolumnę, a maszyna przy reaktorze włoży świeże paliwo. W RBMK możesz też wymienić kasetę suwnicą.
- **Reaktory z pokrywą i basenowy** trzeba wyłączyć i otworzyć. Kasety przenosi **suwnica**.

### Wymiana paliwa

Na rysunku elektrowni stoją **basen na paliwo**, **suwnica**, **dostawa paliwa** i **plac z pojemnikami**. To zwykłe elementy z listy: możesz je przesuwać i powiększać. Bez nich elektrownia pracuje, ale paliwa nie wymieni. Czego brakuje, mówi Sprawdzenie projektu.

W czasie pracy kliknij basen albo przycisk **Wymiana paliwa**. Kamera podjedzie do reaktora, a obok pojawią się przyciski suwnicy. Kliknij miejsce, a hak tam pojedzie; kliknij drugi raz, a chwyci albo puści. Działają też strzałki i spacja.

1. **Otwórz reaktor** i zdejmij z niego części po kolei. W BWR to płyta osłonowa, pokrywa, osuszacz i separator pary. Gdy pokrywa stoi z boku, szyb zalewa woda, bo tylko ona osłania ludzi przed promieniowaniem.
2. Świeże kasety z dostawy najpierw postaw w basenie. Najciemniejsze kasety z rdzenia odłóż do basenu, a na ich miejsce wstaw zielone.
3. Odstaw części w odwrotnej kolejności, zamknij reaktor i zrób rozruch.

Im szerszy basen, tym więcej ma miejsc. Najstarsze, już chłodne kasety włóż do **pojemnika** i wywieź na plac, gdzie chłodzi je samo powietrze.

Uważaj na licznik **mnożenia neutronów**. Dwie świeże kasety obok siebie są jeszcze bezpieczne, trzy już nie: reakcja rusza w basenie i masz **wypadek krytyczny**. Zostawiaj puste miejsca albo użyj stojaka z płytami boru. Gdy jednak błyśnie, odsuń kasetę albo wlej bor.

**Okręt podwodny** wymienia paliwo w stoczni, w suchym doku, więc tam ten sam przycisk pokazuje dok. CANDU i reaktor z kulami mają własne maszyny, a statek kosmiczny leci z jednym zapasem uranu.

## Próby awarii

Do projektu możesz dołożyć **zabezpieczenia**: generator awaryjny, akumulatory, zbiornik pod azotem, filtr upustu i drugi wtrysk. Każde kosztuje. Wtrysk to zbiornik z wodą, pompa i zawór na rurze do reaktora. Zapas w zbiorniku ubywa, a gdy się skończy, pompa bierze wodę z dna obudowy. Przycisk **Próby awarii** przeprowadza elektrownię przez pięć wypadków, między innymi zanik sieci i tsunami, i mówi, co zawiodło.

Próby liczy komputer, tak jakby nikt nie siedział za sterami. Przy większości z nich jest też przycisk **Przejdź sam**: ta sama awaria na twoim projekcie, ale sterujesz ty. Spokojne godziny mijają szybko, a gdy coś się dzieje, czas zwalnia. Karta na dole mówi, ile zostało i jak blisko jest porażka, a ocena na końcu porównuje cię z automatem. Próba zdana ręcznie liczy się do odbioru zlecenia, dopóki nie zmienisz projektu.

Gotowy BWR zdaje dwie próby z pięciu, bo jego jedyny generator stoi w piwnicy, jak w Fukushimie. Da się zdać wszystkie i zmieścić w budżecie.

## Gdy coś się zepsuje

Awarię wywołasz przyciskiem po lewej albo klikając rurę. W czasie awarii panel **Co zrobić** podaje następny ruch, na przykład kiedy wcisnąć SCRAM, otworzyć obejście turbiny albo wyłączyć wtrysk. Tych samych ruchów uczą lekcje z rozdziałów Wycieki i Awarie. Podpowiedzi nie ma na dyżurze ani w scenariuszu Fukushima: tam radzisz sobie sam.

Pompy tłoczą wodę, a nie parę. Gdy reaktor traci wodę i zaczyna wrzeć, przy pompie zobaczysz napis **zasysa parę**: drży, hałasuje i daje coraz mniej wody.

## Stabilizator ciśnienia

W reaktorach PWR, CANDU i na okręcie kliknij stabilizator na rysunku. Zwykle pilnuje go automat. Możesz też przejąć go sam: grzałki podnoszą ciśnienie, prysznic je obniża, a dwa zawory dopuszczają albo upuszczają wodę. Upuszczona woda jest promieniotwórcza, dlatego idzie do oczyszczania i wraca do obiegu. Para z zaworu bezpieczeństwa skrapla się w PWR w zbiorniku zrzutowym na podłodze obudowy, a w CANDU i na okręcie w basenie na jej dnie. Najłatwiej nauczyć się tego w lekcji **Stabilizator ciśnienia**.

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

Złoże wyższe zostaje bezpieczne, ale hel trudniej się przez nie przeciska. Dmuchawa bierze prąd z tego samego generatora: w gotowym projekcie 4 MW, a w dwa razy wyższym 28 MW. Moc na ekranie jest już o to mniejsza, a przy **Sama zużywa** widać, ile z tego bierze dmuchawa.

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

Część **Zlecenia** na górze ekranu startowego to budowa coraz większych elektrowni: BWR 450, 1350 i 2000 MW, PWR 950 i 1600 MW, RBMK 1000 i 1500 MW, CANDU 650 MW i 150 MW z dwóch małych HTR, a na końcu 3000 MW z dwóch wielkich bloków. Miasto podaje rodzaj reaktora, moc i budżet. Zaczynasz od małego gotowca albo pustej kartki i powiększasz, aż elektrownia da dość prądu, zmieści się w cenie i zda próby. Zaliczona elektrownia zostaje Twoja: następne zlecenie na ten sam reaktor (BWR, PWR i RBMK) możesz zacząć od niej. Płacisz wtedy tylko za to, co nowe albo powiększone. Przesuwanie nic nie kosztuje, a za części usunięte i zmniejszone nikt nie odda pieniędzy. Strona zlecenia pokazuje, jak wyglądała przedtem i jak urosła. Gdy zaliczysz zlecenie jeszcze raz, dalej przechodzi ostatnia zaliczona elektrownia. Tu kosztuje każdy element, nie tylko zabezpieczenia. Obok zamówionego prądu widzisz przewidywany i to, co go ogranicza, a pod spodem próby, które zrobi miasto. **Cennik** w panelu projektu zaczyna się od najdroższego: kliknij pozycję, a gra zaznaczy ten element. Gdy zbiornik albo obudowa są o wiele za duże na swój rdzeń, przeczytasz o tym pod cennikiem. Zbyt małej obudowy miasto nie przyjmie: przy awarii rozszczelniłoby ją ciśnienie. Potem **Odbiór** sprawdza pracę pełną mocą i wybrane awarie, a na koniec czeka dyżur we własnej elektrowni. Dobry wynik dyżuru daje premię do następnego budżetu, a do tego przechodzi 30% pieniędzy zaoszczędzonych na zaliczonym projekcie, najwyżej 150 mln zł. Karta zlecenia pamięta osobno najlepszy wynik i najniższą cenę, więc możesz raz zbudować bezpiecznie, a raz tanio. Porażka nic nie kosztuje.

**Zlecenia na RBMK** (1000 i 1500 MW) są inne. Walczak, pompa obiegowa i basen są tu częścią reaktora, więc rosną i kosztują razem z nim. Reaktor jest tani, bo nie ma pełnej obudowy, ale miasto odtwarza na nim **noc w Czarnobylu**: bardzo mała moc, zwalniające pompy i przycisk awaryjny. Gotowy projekt wybucha. Ratują go zmiany, które po 1986 roku dostały prawdziwe RBMK, a tu kosztują: nowe pręty albo droższe paliwo 2,4%. Na 1500 MW ktoś naciska przycisk o pół minuty później i same pręty już nie wystarczą. Wzór to Ignalina na Litwie: jej bloki miały dawać 1500 MW, a po Czarnobylu pracowały z ograniczoną mocą.

W zleceniach na 950 MW i więcej (poza Aglomeracją) w co drugim dyżurze zamiast ukrytej usterki przychodzi **nagła awaria**: znika sieć i diesel nie rusza, pęka rura i wtrysk nie rusza albo w BWR i RBMK staje dopływ wody. Czas sam zwalnia do 1×, prąd przestaje się liczyć, a ty przez 4 godziny ratujesz rdzeń. Zepsute są **dwa urządzenia, a ekipa jest jedna**. Tablica pod rysunkiem pokazuje cztery miejsca, a przy każdym objaw, np. „napięcie jest, przepływ 0 kg/s”, i ile minut może potrwać naprawa. Co się zepsuło, trzeba z tych objawów wywnioskować. Kliknięcie wysyła ekipę, a gdy ją przerzucisz, jej praca nie przepada. Zanim skończy, w rdzeniu może zabraknąć wody. Czas kupują: w BWR i RBMK zawory i wozy strażackie, w PWR obejście turbiny, a do tego to, co zbudowano. Automat zaworów też nie działa, więc otwierasz je sam. Bez prądu otwarte zawory ratują projekt ze zbiornikiem z azotem, a topią taki, który ma tylko drugi wtrysk. Na koniec gra mówi, skąd wzięła się woda i co by pomogło. Gdy steruje program, nagłych awarii nie ma.

Poza pierwszym zleceniem i tymi na dwa bloki żółta linia na wykresie to tylko **prognoza**. Prawdziwe miasto trzy razy na dobę przez kilka godzin chce wyraźnie więcej albo mniej, więc patrz na liczbę obok wykresu. Od 950 MW usterki mogą być dwie, a gdy steruje program, zawsze są dwie.

We wszystkich zleceniach poza pierwszym i tymi na dwa bloki może też **stanąć jedna pompa**. Miasto dalej chce prądu, więc liczy się to, co zbudowano. Trzy pompy po 50% nawet tego nie odczują. Dwie po 50% w obiegu chłodzenia też wystarczą, a przy wodzie zasilającej trzeba od razu zmniejszyć moc, i nie w każdym reaktorze to pomoże. Jedyna pompa wyłącza reaktor: to kosztuje 30 punktów, a dyżur kończy się po godzinie. Ekipa naprawia pompę w 20 minut, także w czasie pracy bloku. Każda następna pompa w tym samym obiegu kosztuje dodatkowo 15 mln zł, a panel pompy mówi, co zostanie, gdy się zepsuje.

**Aglomeracja: 3000 MW** to zadanie dodatkowe, niepotrzebne do ukończenia zleceń: dwa BWR dla jednego miasta. Każdy blok ma własny projekt i własne próby, a moc i cena liczą się razem. Bloki mogą być różne, ale każdy musi dać co najmniej 1200 MW. Między blokami przełączasz się zakładkami nad rysunkiem albo klawiszem Tab, a **Taki sam jak blok 1** kopiuje gotowy projekt. Na dyżurze pracują oba naraz i w jednym coś się psuje. Ekipa jest jedna i naprawia dopiero wtedy, gdy zmniejszysz moc chorego bloku poniżej 15%, a naprawa trwa 4 godziny. Zatrzymasz go od razu, na wieczornym szczycie, czy poczekasz do nocy, choć usterka rośnie? Zakładka drugiego bloku cały czas pokazuje jego prąd i stan, a jego moc zmienisz bez przełączania.

**Wyspa: 150 MW** działa tak samo, ale jej dwa bloki to małe reaktory z kulami, wzorowane na chińskim HTR-PM. Każdy musi dać co najmniej 60 MW. Jedna wysoka wieża nie wystarczy, bo jej dmuchawa zużywa trzecią część prądu. Dlaczego tak jest, pokazuje lekcja **Dwa małe zamiast jednego**.

## Klawisze

| Klawisz | Działanie |
|---|---|
| Spacja | uruchom albo zatrzymaj czas |
| 1, 2, 3, 4 | tempo 1×, 10×, 60×, 600× |
| Tab | drugi blok, gdy elektrownia ma dwa |
| V | schemat albo widok realistyczny |
| S | SCRAM, czyli natychmiastowe wsunięcie prętów |
| Strzałki, spacja | przy wymianie paliwa: sąsiednie miejsce, chwyć albo puść |
| F, R, Del | odwróć, obróć, usuń zaznaczony element |
| Ctrl+Z, Ctrl+Y, Ctrl+S | cofnij, ponów, zapisz projekt |
| L, H, F11 | język, HDR, pełny ekran |

Gra startuje w języku systemu: po polsku w polskim, po angielsku w każdym innym. Przycisk PL/EN albo klawisz L go zmienia, a gra zapamięta wybór.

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
| Kod w tym repo | policzone z wzorów przez [tools/synteza.py](tools/synteza.py), bez nagrań i bez modeli AI | [GPL](LICENSE), jak cały kod |
| Gotowe programy z Releases i gra w przeglądarce | wygenerowane w ElevenLabs i wbudowane w grę | [tylko jako część gry](docs/dzwieki-w-programach.md) |

Warunki ElevenLabs pozwalają wbudować dźwięki w grę, ale nie pozwalają udostępniać ich jako osobnych plików. Dlatego nie ma ich w repo.

*The ready-made builds in Releases and the browser version contain sound effects generated with ElevenLabs. Their terms allow the sounds inside a game but not as separate files, so this repository ships its own synthesised sounds instead. Everything else is identical.*

## Licencja

Copyright (c) 2026 Bartosz Sosnowski. Kod i dźwięki z tego repo są na licencji [GNU GPL w wersji 3](LICENSE) albo, do wyboru, nowszej. Wolno je używać, zmieniać i przekazywać dalej, ale kto rozpowszechnia grę albo jej przeróbkę, musi udostępnić jej kod na tej samej licencji. Program jest bez żadnej gwarancji. Obrazy z Poly Haven są w domenie publicznej (CC0), a three.js ma licencję [MIT](web/vr/lib/LICENCJA-three.txt). Czcionka Barlow ma własną licencję, [OFL](assets/font/OFL.txt).
