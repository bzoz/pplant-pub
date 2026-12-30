# Prowadzi moc i szuka usterki.
# Wzorem jest pierwsza minuta pracy.

sekundy = 0
wzor_prozni = 0
wzor_boru = 0
winny = ""

def szukaj(e):
    global wzor_prozni, wzor_boru, winny
    proznia = e.proznia / e.moc_reaktora
    if wzor_prozni == 0:
        wzor_prozni = proznia
        wzor_boru = e.bor
    # Automat dodaje bor tylko wtedy, gdy pręty są głęboko.
    if e.prety > 0.2 or e.bor < wzor_boru:
        wzor_boru = e.bor
    if e.skazona_para:
        winny = "Rurki wytwornicy pary"
    elif e.grzalki and e.prysznic:
        winny = "Prysznic stabilizatora"
    elif e.bor > wzor_boru + 10:
        winny = "Zawór z roztworem boru"
    elif e.woda_w_podgrzewaczu is not None and e.woda_w_podgrzewaczu > 40:
        winny = "Rurki podgrzewacza"
    elif e.woda_w_parze is not None and e.woda_w_parze > 23:
        winny = "Osuszacz turbiny"
    elif proznia > 1.25 * wzor_prozni:
        winny = "Pompa chłodząca"
    if winny != "":
        print("Wyślij ekipę:", winny)

def krok(e):
    global sekundy
    sekundy += 1
    if sekundy % 60 == 0:
        if winny == "" and e.moc > 0.5 * e.pelna_moc:
            szukaj(e)
        brak = e.zapotrzebowanie - e.moc
        e.moc_zadana += 0.5 * brak / e.pelna_moc
