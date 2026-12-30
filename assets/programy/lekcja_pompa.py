def krok(e):
    brak = e.zapotrzebowanie - e.moc
    print(round(brak))
    e.moc_zadana = e.zapotrzebowanie / e.pelna_moc
    if e.proznia > 14:
        e.ekipa = "Pompa chłodząca"