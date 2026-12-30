def krok(e):
    e.moc_zadana = e.zapotrzebowanie / e.pelna_moc
    brak = e.zapotrzebowanie - e.moc
    if brak > 80 and not e.naprawione:
        e.ekipa = "Zawór obejścia turbiny"