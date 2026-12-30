// Ktory wyglad rysowac. Zwykly nie wie o drugim nic: `K` jest wtedy puste, shadery zostaja co do znaku takie same i nic wiecej sie nie pobiera.
// Low-poly (`wybor.js`) wczytuje katalog `lowpoly/`: oszczedne bryly o plaskich sciankach, barwy i zmierzch z realistycznego widoku 2D.
// Pytanie pada raz, przy wczytaniu modulow, wiec zmiana wygladu wczytuje je od nowa: strona cala siebie, a gra drugi zestaw spod innego adresu.
import { wybrany, LOW, ZWYKLY, DRUGI } from './wybor.js';
export const STYL = !globalThis.bryla ? wybrany() : import.meta.url.includes(DRUGI) ? LOW : ZWYKLY;
export const K = STYL === LOW ? await import('./lowpoly/lowpoly.js') : null;
/** Obrazy oba wyglady biora spod jednego adresu, zeby nie pobierac ich dwa razy. */
export const skad = (plik, modul) => new URL(plik, modul.replace(DRUGI, '/vr/'));
/** Klatka spaceru w srodku; `p` to sala, w ktorej stoi gracz, a `noc` mowi, o ile rozjasnic obraz, gdy lampy zgasly. */
export const klatka = K ? K.klatka : (renderer, scene, camera, p, noc) => renderer.render(scene, camera);
/** Klatka na ekran: zwykly wyglad rysuje wprost. */
export const rysuj = K ? K.rysuj : (renderer, scene, camera) => renderer.render(scene, camera);
