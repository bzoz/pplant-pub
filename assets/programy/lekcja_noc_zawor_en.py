def step(e):
    e.target = e.demand / e.full_power
    missing = e.demand - e.power
    if missing > 80 and not e.repaired:
        e.crew = "Turbine bypass valve"