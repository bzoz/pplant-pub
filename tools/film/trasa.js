async ({ w, a, idz, drzwi, skok, czekaj, pisz, PI, koniec }) => {
  await skok('teren', 'brama'); for (let i = 0; i < 60; i++) { w.tick(1 / 60); await new Promise(q => setTimeout(q, 12)); } const b = w.teren.brama; pisz('Elektrownia PWR', 'Reaktor wodny ciśnieniowy. Zapraszam do środka.');
  await czekaj(2.6); await idz(b.x - 2, b.z + 9, { prosto: true, v: 3.4, c: { p: [b.x - 4, 13, b.z - 6] }, az: 4 }); await idz(b.x, b.z + 2.4, { prosto: true, v: 2.6, c: { p: [b.x, 2.2, b.z] }, az: 0.7 });
  await skok('korytarz', 'wejscie'); await czekaj(0.5); await idz(3.2, 0, { v: 1.8, prosto: true, az: 0.4 }); await drzwi('maszynownia');
  pisz('Hala turbin', 'Para z wytwornic kręci tu wałem 3000 razy na minutę.'); await idz(6.6, -14.4, { c: { p: [3.8, 1.8, -8.5] } }); await czekaj(1.6); await idz(12.6, 3, { v: 2.6, c: null }); await idz(13.6, 3.6, { v: 1.5, c: { p: [26, 3, 0] } }); await czekaj(2.4);
  await skok('maszynownia', 'galeria', [[6.2, 0, 16.3], -PI / 2 + 0.1, 0.12]); await czekaj(0.3); await idz(14.9, 16.3, { v: 1.7, prosto: true, c: { p: [26, 7.5, 13] } }); await idz(25, 16.3, { v: 2, prosto: true, c: { p: [36, 2.5, 0] } }); await czekaj(2.6);
  await skok('maszynownia', 'dol'); pisz('Pod turbiną', 'Skraplacz zamienia parę z powrotem w wodę.'); await idz(16.6, 0.5, { v: 1.9, c: { p: [24, -5.5, 0] } }); await czekaj(1.5);
  await skok('korytarz', 'wejscie', [[6.5, 0, 0], -PI / 2]); await czekaj(0.4); await drzwi('sterownia');
  pisz('Nastawnia', 'Stąd operatorzy prowadzą cały blok.'); await czekaj(1.8, { p: [0, 1.7, -8] }); const m = w.pokoj.d.miejsca.reaktor; await idz(m.pos[0], m.pos[2], { v: 1.6, az: 0.2 }); w.nad = w.p.clone().set(...m.nad); await czekaj(3.6, { p: [0, 0.82, -7.4] }); w.nad = null; await czekaj(2.6, { p: [2.5, 2, -9] });
  await skok('korytarz', 'wejscie', [[12, 0, 0], -PI / 2]); await czekaj(0.3); await drzwi('basen');
  pisz('Basen paliwowy', 'Zużyte paliwo stygnie pod wodą, która zatrzymuje promieniowanie.'); await idz(0.75, 3.8, { c: { p: [6, -2, -1] } }); await czekaj(1.6); await idz(10.4, 4, { v: 1.9, c: { p: [10.4, -3, -2] } }); await idz(10.4, 0.6, { v: 1.2, prosto: true, c: { p: [9.2, -7, -2.6] } }); await czekaj(3);
  await skok('korytarz', 'wejscie', [[19, 0, 0], -PI / 2]); await czekaj(0.3); await drzwi('sluza'); pisz('Śluza', 'Jedne drzwi otwierają się dopiero, gdy drugie są zamknięte.'); await drzwi('reaktor');
  pisz('Pod kopułą', 'Trzy wytwornice pary stoją wokół reaktora.'); await czekaj(3.6, { p: [6, 13, 8] }); await idz(-3.2, 5.2, { v: 1.7 }); pisz('Reaktor', 'Rdzeń jest zamknięty w środku. Pod płytą i osłoną są napędy prętów.'); await czekaj(3.6, { p: [0, -4, 0] }); await czekaj(3.2, { p: [3, 22, -8] });
  await idz(-0.9, -13.85, { v: 2.6 }); await idz(-9.7, -13.85, { v: 1.7, prosto: true, c: { kat: [PI / 2, -0.35] } }); await idz(-9.7, -12.75, { v: 1.2, prosto: true, c: { kat: [-PI / 2 - 0.2, -0.3] } }); await idz(-0.9, -12.75, { v: 1.7, prosto: true, c: { kat: [-PI / 2, -0.3] } });
  await skok('reaktor', 'pompy'); pisz('Pompy główne', 'Przetłaczają wodę między reaktorem a wytwornicami.'); await czekaj(2.6); await czekaj(3.4, { kat: [w.yaw + 0.45, 0.3] }); await koniec();
}
