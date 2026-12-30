# Runs the power and looks for the fault.
# The first minute of work is the reference.

seconds = 0
normal_vacuum = 0
normal_boron = 0
guilty = ""

def search(e):
    global normal_vacuum, normal_boron, guilty
    vacuum = e.vacuum / e.reactor_power
    if normal_vacuum == 0:
        normal_vacuum = vacuum
        normal_boron = e.boron
    # Automatics add boron only when the rods are deep.
    if e.rods > 0.2 or e.boron < normal_boron:
        normal_boron = e.boron
    if e.contaminated_steam:
        guilty = "Steam generator tubes"
    elif e.heaters and e.spray:
        guilty = "Pressurizer spray"
    elif e.boron > normal_boron + 10:
        guilty = "Boron solution valve"
    elif e.heater_level is not None and e.heater_level > 40:
        guilty = "Heater tubes"
    elif e.steam_moisture is not None and e.steam_moisture > 23:
        guilty = "Turbine moisture separator"
    elif vacuum > 1.25 * normal_vacuum:
        guilty = "Cooling pump"
    if guilty != "":
        print("Send the crew:", guilty)

def step(e):
    global seconds
    seconds += 1
    if seconds % 60 == 0:
        if guilty == "" and e.power > 0.5 * e.full_power:
            search(e)
        missing = e.demand - e.power
        e.target += 0.5 * missing / e.full_power
