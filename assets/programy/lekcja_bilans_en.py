seconds = 0
before = 100
balance = 0
def step(e):
    global seconds, before, balance
    e.target = e.demand / e.full_power
    seconds += 1
    if seconds % 300 == 0:
        change = e.vacuum - before
        print(round(change, 2))
        before = e.vacuum
        if change > 0.1:
            e.crew = "Cooling pump"
    balance += (e.steam - e.feedwater) / 1000
    if seconds % 300 == 0:
        print(round(balance, 1))