// Przycisk Wstecz telefonu cofa w grze, zamiast z niej wychodzic. Strona trzyma w historii kilka wlasnych wpisow: kazde cofniecie zdejmuje jeden
// i mowi grze, zeby zrobila krok wstecz. Przegladarka pomija wpisy dodane bez udzialu gracza, wiec zapas uzupelnia sie tylko po dotknieciu.
const ZAPAS = 8, dotyk = /Android|iPhone|iPad|Mobile/.test(navigator.userAgent) || matchMedia('(any-pointer: coarse)').matches;
const ile = () => history.state?.wstecz ?? 0;

/** `krok` cofa o jeden krok i oddaje `false`, gdy nie ma juz dokad: nastepne cofniecie wychodzi wtedy ze strony. */
export function wstecz(krok) {
  if (!dotyk) return; let teraz = ile(), schodzi = false;
  const uzupelnij = () => { if (schodzi) return; for (let n = ile(); n < ZAPAS;) history.pushState({ ...history.state, wstecz: ++n }, ''); teraz = ile(); };
  for (const k of ['pointerup', 'click', 'keyup']) addEventListener(k, uzupelnij, true);
  addEventListener('popstate', () => {
    const n = ile(), cofa = n < teraz; teraz = n; if (schodzi) { schodzi = false; return; }
    if (cofa && !krok() && n) { schodzi = true; history.go(-n); }
  });
}
/** Krok wstecz w spacerze po elektrowni; `false`, gdy gracz nie spaceruje. */
export function zeSpaceru(app) {
  const w = app?.walk; if (!w) return false; if (w.wchodzi) return true; if (!w.on) return false;
  if (w.hud.otwarta) w.hud.lista(false); else if (w.hud.karta) w.hud.wiesc(null); else if (document.body.classList.contains('panel')) w.hud.bPanel.click(); else w.wyjdz(); return true;
}
