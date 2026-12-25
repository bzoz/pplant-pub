# Runs the power and looks for the fault.
# The first minute of work is the reference.

seconds = 0
balance = 0
normal_output = 0
normal_vacuum = 0
guilty = ""

def search(e):
    global normal_output, normal_vacuum, guilty
    # How much power does one megawatt of heat give?
    output = e.power / e.reactor_power
    vacuum = e.vacuum / e.reactor_power
    if normal_output == 0:
        normal_output = output
        normal_vacuum = vacuum
    if balance > 10:
        guilty = "water level sensor"
    elif output < 0.93 * normal_output:
        guilty = "turbine bypass valve"
    elif vacuum > 1.25 * normal_vacuum:
        guilty = "cooling pump"
    if guilty != "":
        print("Send the crew:", guilty)

def step(e):
    global seconds, balance
    seconds += 1
    # Tonnes of water lost in this hour.
    balance += (e.steam - e.feedwater) / 1000
    if seconds % 60 == 0:
        missing = e.demand - e.power
        e.target += 0.5 * missing / e.full_power
        if guilty == "" and e.power > 0.5 * e.full_power:
            search(e)
    if seconds % 3600 == 0:
        balance = 0
