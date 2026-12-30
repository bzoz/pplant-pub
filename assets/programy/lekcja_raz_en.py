def step(e):
    missing = e.demand - e.power
    print(round(missing))
    e.target = e.demand / e.full_power
    if e.vacuum > 14 and not e.repaired:
        e.crew = "Cooling pump"