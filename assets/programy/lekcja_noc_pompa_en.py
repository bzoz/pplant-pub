def step(e):
    e.target = e.demand / e.full_power
    missing = e.demand - e.power
    if e.vacuum > 14 and not e.repaired:
        e.crew = "Cooling pump"
    elif missing > 80 and not e.repaired:
        e.crew = "Turbine bypass valve"