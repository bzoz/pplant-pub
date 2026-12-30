# Prowadzi moc i szuka usterki.
# Wzorem jest pierwsza minuta pracy.

sekundy = 0
wzor_prozni = 0
winny = ""

def szukaj(e):
    global wzor_prozni, winny
    proznia = e.proznia / e.moc_reaktora
    if wzor_prozni == 0:
        wzor_prozni = proznia
    if e.skazona_para:
        winny = "Rurki wytwornicy pary"
    elif e.grzalki and e.prysznic:
        winny = "Prysznic stabilizatora"
    elif e.moderator < 0.98:
        winny = "Zbiornik moderatora"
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
