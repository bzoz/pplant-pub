# Raz na minutę dodaje połowę tego, czego brakuje.

sekundy = 0

def krok(e):
    global sekundy
    sekundy += 1
    if sekundy % 60 == 0:
        brak = e.zapotrzebowanie - e.moc
        e.moc_zadana += 0.5 * brak / e.pelna_moc
