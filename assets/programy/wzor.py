# Wzorcowy program do Doby na próbę, do każdego reaktora z dyżurem.
# Prowadzi moc, a usterek szuka przez całą dobę: po naprawie jednej patrzy dalej.

sekundy = 0
bilans = 0
wzor_pradu = 0
wzor_prozni = 0
wzor_boru = 0
spokoj = 0
# Tu ekipa już była, a dwa razy to samo się nie psuje.
raz = ""
dwa = ""

def nowe(miejsce):
    return miejsce != raz and miejsce != dwa

def szukaj(e):
    global wzor_pradu, wzor_prozni, wzor_boru
    prad = e.moc / e.moc_reaktora
    proznia = e.proznia / e.moc_reaktora
    if wzor_pradu == 0:
        wzor_pradu = prad
        wzor_prozni = proznia
    # Zła próżnia też zabiera prąd, więc najpierw pompa, a potem obejście.
    if proznia > 1.25 * wzor_prozni and nowe("Pompa chłodząca"):
        return "Pompa chłodząca"
    if e.woda_w_podgrzewaczu is not None and e.woda_w_podgrzewaczu > 40 and nowe("Rurki podgrzewacza"):
        return "Rurki podgrzewacza"
    if e.woda_w_parze is not None and e.woda_w_parze > 23 and nowe("Osuszacz turbiny"):
        return "Osuszacz turbiny"
    if e.hel is not None:
        if e.hel < 0.98 and nowe("Rury z helem"):
            return "Rury z helem"
        if e.obieg < 0.95 * e.moc_zadana and nowe("Dmuchawa helu"):
            return "Dmuchawa helu"
        return ""
    if e.stabilizator is None:
        if bilans > 10 and nowe("Czujnik poziomu wody"):
            return "Czujnik poziomu wody"
        if prad < 0.93 * wzor_pradu and nowe("Zawór obejścia turbiny"):
            return "Zawór obejścia turbiny"
        return ""
    if e.skazona_para and nowe("Rurki wytwornicy pary"):
        return "Rurki wytwornicy pary"
    if e.grzalki and e.prysznic and nowe("Prysznic stabilizatora"):
        return "Prysznic stabilizatora"
    if e.moderator is not None:
        if e.moderator < 0.98 and nowe("Zbiornik moderatora"):
            return "Zbiornik moderatora"
        return ""
    if e.bor is not None:
        # Automat dodaje bor tylko wtedy, gdy pręty są głęboko.
        if wzor_boru == 0 or e.prety > 0.2 or e.bor < wzor_boru:
            wzor_boru = e.bor
        if e.bor > wzor_boru + 10 and nowe("Zawór z roztworem boru"):
            return "Zawór z roztworem boru"
    return ""

def krok(e):
    global sekundy, bilans, spokoj, raz, dwa
    sekundy += 1
    bilans += (e.para - e.woda) / 1000
    if e.ekipa != "":
        # Po naprawie wskaźniki wracają do normy kilkanaście minut.
        spokoj = sekundy + 1200
    if sekundy % 60 == 0:
        if e.ekipa == "" and not e.naprawione and sekundy > spokoj and e.moc > 0.5 * e.pelna_moc:
            winny = szukaj(e)
            if winny != "":
                print("Wysyłam ekipę:", winny)
                e.ekipa = winny
                dwa = raz
                raz = winny
        brak = e.zapotrzebowanie - e.moc
        e.moc_zadana += 0.5 * brak / e.pelna_moc
    if sekundy % 3600 == 0:
        bilans = 0
