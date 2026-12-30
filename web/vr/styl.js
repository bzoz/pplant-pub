// Ktory wyglad rysowac. Zwykly nie wie o drugim nic: `K` jest wtedy puste, shadery zostaja co do znaku takie same i nic wiecej sie nie pobiera.
// `?styl=lowpoly` wczytuje katalog `lowpoly/`: oszczedne bryly o plaskich sciankach, barwy i zmierzch z realistycznego widoku 2D.
const styl = new URLSearchParams(globalThis.location?.search ?? '').get('styl');
export const K = styl === 'lowpoly' ? await import('./lowpoly/lowpoly.js') : null;
/** Klatka spaceru w srodku; `p` to sala, w ktorej stoi gracz, a `noc` mowi, o ile rozjasnic obraz, gdy lampy zgasly. */
export const klatka = K ? K.klatka : (renderer, scene, camera, p, noc) => renderer.render(scene, camera);
/** Klatka na ekran: zwykly wyglad rysuje wprost. */
export const rysuj = K ? K.rysuj : (renderer, scene, camera) => renderer.render(scene, camera);
