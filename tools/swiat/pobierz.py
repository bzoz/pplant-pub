# Pobiera zdjecia i modele CC0 z polyhaven.com do pustego katalogu: python -I pobierz.py pobrane
# Dalej: niebo.py, materialy.py, drzewa.py (Blender), atlas.py i mapa.py. Strona dostaje tylko ich wyniki.
import sys, json, os, urllib.request
from concurrent.futures import ThreadPoolExecutor
out = sys.argv[1]
TEX = 'concrete_wall_008 box_profile_metal_sheet green_metal_rust asphalt_02 excavated_soil_wall bitumen concrete_floor_worn_001 gravel_floor_02 grass_ground forrest_ground_01 farm_soil'.split()
HDR = 'kloofendal_48d_partly_cloudy_puresky kloppenheim_06_puresky'.split()
MOD = 'fir_tree_01 pine_tree_01 jacaranda_tree tree_small_02 island_tree_01 searsia_lucida'.split()
def get(u): return urllib.request.urlopen(urllib.request.Request(u, headers={'User-Agent': 'asset-fetch/1.0'}), timeout=120).read()
def spis(n): return json.loads(get('https://api.polyhaven.com/files/' + n))
def save(u, p):
    if os.path.exists(p) and os.path.getsize(p): return
    os.makedirs(os.path.dirname(p), exist_ok=True); b = get(u); open(p, 'wb').write(b)
jobs = []
for t in TEX:
    f = spis(t)
    for k in ('Diffuse', 'nor_gl', 'Rough', 'AO'):
        if f.get(k): q = f[k]['1k']; u = (q.get('jpg') or q['png'])['url']; jobs.append((u, f'{out}/tex/{t}/{k}.' + u.rsplit('.', 1)[1]))
for h in HDR: jobs.append((spis(h)['hdri']['8k']['hdr']['url'], f'{out}/hdr/{h}.hdr'))
for m in MOD:
    f = spis(m)['blend']; q = (f.get('2k') or f['1k'])['blend']; jobs.append((q['url'], f'{out}/mod/{m}/{m}.blend'))
    for p, v in q['include'].items(): p = p.replace('\\', '/'); assert '..' not in p and not os.path.isabs(p); jobs.append((v['url'], f'{out}/mod/{m}/{p}'))
with ThreadPoolExecutor(8) as e: list(e.map(lambda j: save(*j), jobs))
print(len(jobs), 'plikow')
