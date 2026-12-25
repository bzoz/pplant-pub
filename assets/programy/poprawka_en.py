# Once a minute adds half of what is missing.

seconds = 0

def step(e):
    global seconds
    seconds += 1
    if seconds % 60 == 0:
        missing = e.demand - e.power
        e.target += 0.5 * missing / e.full_power
