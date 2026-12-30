// Jeden przelacznik na jeden model: schemat 2D, widok z zewnatrz i spacer pokazuja te same urzadzenia w tych samych miejscach, a po nacisnieciu
// „Wejdz do srodka” chodzi sie po tym samym modelu, ktory widac z zewnatrz.
/** `true` wlacza to wszystkim. Na razie dziala po dopisaniu `?wnetrze=model` do adresu; `?wnetrze=sale` zawsze przywraca osobne sale. */
const DOMYSLNIE = false;
/** Typy elektrowni, ktore sa juz sprawdzone. Reszta wyglada i dziala po staremu. */
const TYPY = new Set(['pwr', 'rbmk']);

const dopisek = new URLSearchParams(globalThis.location?.search ?? '').get('wnetrze');
export const wlaczone = dopisek === 'model' || DOMYSLNIE && dopisek !== 'sale';
/** Czy ta elektrownia ma wygladac jak na schemacie; `L` to uklad z gry. */
export const zgodna = L => wlaczone && TYPY.has(L.fuel) && !L.hull && !L.engine;
