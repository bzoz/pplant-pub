// Jeden przelacznik na jeden model: schemat 2D, widok z zewnatrz i spacer pokazuja te same urzadzenia w tych samych miejscach, a po nacisnieciu
// „Wejdz do srodka” chodzi sie po tym samym modelu, ktory widac z zewnatrz.
/** `true` wlacza to wszystkim, tak jest od wersji 0.4.4. `?wnetrze=sale` w adresie przywraca osobne sale; biora je skrypty, ktore wypiekaja swiatlo tych sal. */
const DOMYSLNIE = true;
/** Typy elektrowni, ktore sa juz sprawdzone. Reszta wyglada i dziala po staremu. */
const TYPY = new Set(['pwr', 'rbmk']);

const dopisek = new URLSearchParams(globalThis.location?.search ?? '').get('wnetrze');
export const wlaczone = dopisek === 'model' || DOMYSLNIE && dopisek !== 'sale';
/** Czy ta elektrownia ma wygladac jak na schemacie; `L` to uklad z gry. */
export const zgodna = L => zHala(L) && !!L.hala?.site && ['store', 'crane'].every(k => L.items.some(i => i.kind === k));
/** Czy ta elektrownia otwiera sie od razu z hala paliwa. Bez basenu i suwnicy nie ma jak na schemacie, wiec chodzi sie wtedy po osobnych salach. */
export const zHala = L => wlaczone && TYPY.has(L.fuel) && !L.hull && !L.engine;
