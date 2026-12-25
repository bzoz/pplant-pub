# Prowadzi moc i szuka usterki.
# Wzorem jest pierwsza minuta pracy.

sekundy = 0
bilans = 0
wzor_pradu = 0
wzor_prozni = 0
winny = ""

def szukaj(e):
    global wzor_pradu, wzor_prozni, winny
    # Ile prądu daje jeden megawat ciepła?
    prad = e.moc / e.moc_reaktora
    proznia = e.proznia / e.moc_reaktora
    if wzor_pradu == 0:
        wzor_pradu = prad
        wzor_prozni = proznia
    if bilans > 10:
        winny = "czujnik poziomu wody"
    elif prad < 0.93 * wzor_pradu:
        winny = "zawór obejścia turbiny"
    elif proznia > 1.25 * wzor_prozni:
        winny = "pompa chłodząca"
    if winny != "":
        print("Wyślij ekipę:", winny)

def krok(e):
    global sekundy, bilans
    sekundy += 1
    # Tyle ton wody ubyło w tej godzinie.
    bilans += (e.para - e.woda) / 1000
    if sekundy % 60 == 0:
        brak = e.zapotrzebowanie - e.moc
        e.moc_zadana += 0.5 * brak / e.pelna_moc
        if winny == "" and e.moc > 0.5 * e.pelna_moc:
            szukaj(e)
    if sekundy % 3600 == 0:
        bilans = 0
