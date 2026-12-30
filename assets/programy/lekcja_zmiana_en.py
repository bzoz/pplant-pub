seconds = 0
before = 100
def step(e):
    global seconds, before
    e.target = e.demand / e.full_power
    seconds += 1
    if seconds % 300 == 0:
        change = e.vacuum - before
        print(round(change, 2))
        before = e.vacuum
        if change > 0.1:
            e.crew = "Cooling pump"