// Co pokazuja zegary i ktore lampy sie pala. Stan przychodzi z symulacji; to, czego model nie liczy osobno (olej, lozyska), wynika z obrotow, mocy i pradu.
import { stan } from './wyglad.js';
import { G } from './forma.js';
import { shared } from '../look.js';

const jest = v => Math.max(0, Math.min(1, v)), okragla = v => { const e = 10 ** Math.floor(Math.log10(v)); return [1, 1.2, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10].map(q => q * e).find(q => q >= v * 0.999); };
export const prad = S => S[38] < 0.5;
const CO = {
  obroty: S => S[5] * 3000, moc: S => S[3], cisnienie: S => S[4], obudowa: S => S[20], paliwo: S => S[11], basen: S => S[12], poziom: (S, d) => 100 * (1 - jest(S[9])),
  cisnienieMP: S => 10.5 * jest(S[27] * S[5]), cisnienieNP: S => 16 * jest(S[27] * S[5]), proznia: S => 95 * jest(S[5] * 1.6), olej: S => prad(S) ? 5.4 : 5.4 * jest(S[5] * 1.2), lozysko: S => 24 + 42 * jest(S[5]), wodor: () => 4.2, uzwojenie: (S, d) => 28 + 74 * jest(S[3] / (d.moc || 1)) ** 2, petla: S => jest(S[15]) * 100,
};
export const liczba = (co, S, d) => CO[co]?.(S, d) ?? 0;
/** Gorny koniec skali, gdy zalezy od elektrowni. */
export const zakres = (co, d) => okragla({ moc: 1.15 * (d.moc || 1000), cisnienie: 1.25 * (d.cisnienie || 70), obudowa: 6 }[co] ?? 100);
/** Czerwone pole na tarczy. */
export const granica = (co, a, b) => ({ obroty: [3300, b], moc: [b * 0.92, b], cisnienie: [b * 0.9, b], lozysko: [95, b], uzwojenie: [130, b], obudowa: [b * 0.75, b] })[co];

/** Lampy: siec albo diesle, a bez nich akumulatory. Po powrocie pradu lampy rozgrzewaja sie kilka sekund. */
export class Lampy {
  constructor() { this.k = 1; this.a = 0; this.b = 0; this.p = 1; }
  /** Zwraca, czy swiatlo zmienilo sie na tyle, ze trzeba na nowo zrobic odbicia. `pora`: ile lamp pali sie o tej porze; oprawy, ktore sie pala, swieca zawsze tak samo. */
  licz(S, dt, dzien, najwyzej = 1, pora = 1) {
    const jasno = prad(S), cel = Math.min(najwyzej, jasno ? S[40] > 0.5 ? 0.42 : 1 : 0); this.k += (cel - this.k) * (1 - Math.exp(-dt * (cel < this.k ? 14 : 0.9))); if (Math.abs(cel - this.k) < 0.004) this.k = cel; const aw = cel < 1 ? 1 : 0; this.a += (aw - this.a) * (1 - Math.exp(-dt * 6)); this.p += (pora - this.p) * (1 - Math.exp(-dt * 2)); if (Math.abs(pora - this.p) < 0.004) this.p = pora; const sala = this.k * this.p;
    stan.uLampy.value.setRGB(1, 0.985, 0.96).multiplyScalar(sala); stan.uAwaria.value.setRGB(1, 0.78, 0.46).multiplyScalar(this.a * 0.9); const d = dzien; stan.uDzien.value.setRGB(...d); const b = S[26]; stan.uBasen.value.setRGB(0.10, 0.38, 1).multiplyScalar(b);
    const M = stan.uMoc.value; M[G.lampy].setScalar(this.k); M[G.awaryjne].setScalar(this.a); M[G.dzien].set(...d); M[G.stale].setScalar(1); M[G.basen].setScalar(b); stan.uCzas.value = shared.uTime.value; const j = sala + 0.2 * this.a + 0.3 * d[1], z = Math.abs(j - this.b) > 0.06; if (z) this.b = j; return z;
  }
}
