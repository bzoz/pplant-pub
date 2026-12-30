// Ktory wyglad swiata 3D wybral gracz: zwykly albo low-poly. Dopisek `?styl=` w adresie ma pierwszenstwo przed tym, co pamieta przegladarka,
// a bez wyboru wyglad jest low-poly. O wyglad pytaja strona widoku 3D, spacer i gra, wiec wybor maja wspolny.
export const LOW = 'lowpoly', ZWYKLY = 'zwykly', WYGLADY = [[ZWYKLY, 'Wygląd: zwykły'], [LOW, 'Wygląd: low-poly']];
/** Katalog `vr` zapisany inaczej: serwer podaje te same pliki, a dla przegladarki to osobne moduly, wiec oba wyglady mieszcza sie w jednej karcie gry. */
export const DRUGI = '/%76r/';
const KLUCZ = 'elektrownia-styl', znany = s => s === ZWYKLY ? ZWYKLY : LOW, dopisek = () => new URLSearchParams(globalThis.location?.search ?? '').get('styl');
/** Program na komputerze podaje strone za kazdym razem z innego portu, a pamiec strony nalezy do portu. Ciasteczko go nie rozroznia. */
const lokalnie = () => /^(localhost|127\.0\.0\.1)$/.test(globalThis.location?.hostname ?? '');

export function wybrany() {
  const a = dopisek(); if (a !== null) return znany(a);
  try { const c = lokalnie() && document.cookie.split('; ').find(q => q.startsWith(`${KLUCZ}=`))?.slice(KLUCZ.length + 1); if (c) return znany(c); } catch {}
  try { return znany(localStorage.getItem(KLUCZ)); } catch { return LOW; }
}
/** Od teraz ten wyglad. Dopisek o stylu znika z adresu, bo inaczej wygralby po odswiezeniu; wraca tylko wtedy, gdy przegladarka niczego nie pamieta. */
export function zapamietaj(styl) {
  try { localStorage.setItem(KLUCZ, styl); } catch {}
  if (lokalnie()) try { document.cookie = `${KLUCZ}=${styl}; max-age=31536000; path=/; SameSite=Lax`; } catch {}
  const wpisz = f => { const u = new URL(location.href); f(u.searchParams); try { history.replaceState(history.state, '', u.href.replace(/=(?=&|#|$)/g, '')); } catch {} };
  if (dopisek() !== null) wpisz(q => q.delete('styl')); if (wybrany() !== styl) wpisz(q => q.set('styl', styl));
}
