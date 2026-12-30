sekundy = 0
przedtem = 100
def krok(e):
    global sekundy, przedtem
    e.moc_zadana = e.zapotrzebowanie / e.pelna_moc
    sekundy += 1
    if sekundy % 300 == 0:
        zmiana = e.proznia - przedtem
        print(round(zmiana, 2))
        przedtem = e.proznia
        if zmiana > 0.1:
            e.ekipa = "Pompa chłodząca"