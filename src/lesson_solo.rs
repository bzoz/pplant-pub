//! Lekcja o probie awarii, ktora gracz przechodzi sam.

use super::*;
use crate::solo::Exam;
use crate::trial::Case;

fn exam(a: &App, good: fn(&Exam) -> bool) -> bool {
    a.run.as_ref().and_then(|r| r.exam.as_ref()).is_some_and(|e| e.case == Case::Pumps && good(e))
}

pub const HAND: Course = Course {
    name: "Przejdź próbę sam",
    about: "Komputer oblewa próbę, a ty siadasz za sterami i ratujesz rdzeń.",
    fuel: Fuel::Pwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom próby awarii", "Ten PWR ma jeden wtrysk i jednego diesla. Komputer policzy pięć awarii tak, jakby nikt nie siedział za sterami.", Do("Próby awarii", |a| a.trials.as_ref().is_some_and(|t| t.iter().all(|t| t.done.is_some())))),
        s("Usiądź za sterami", "Gdy zawiódł główny wtrysk, rdzeń się stopił. Automat nie zrobił nic, żeby zmniejszyć wyciek, a ty możesz. Awaria będzie dokładnie ta sama.", Do(SOLO, |a| exam(a, |_| true))),
        s("Zmniejsz wyciek", "Wodę wypycha przez dziurę wysokie ciśnienie. Spadnie, gdy wytwornica zabierze z obiegu więcej ciepła. Wypuść z niej parę obejściem turbiny prosto do skraplacza.", Do("Obejście turbiny na 100%", |a| exam(a, |_| true) && plant(a, |p| !p.bypass_auto && p.bypass_set > 0.9))).hold(1),
        s("Wytrzymaj dwie godziny", "Zielony pasek mówi, jak blisko jest porażka. Gdy jest spokojnie, czas płynie szybko, a gdy coś się dzieje, sam zwalnia.", Do("Tempo auto", |a| exam(a, |e| e.graded && e.done.is_some_and(|d| d.good)))).hold(2),
        s("Przeczytaj ocenę", "Obok twoich liczb są liczby z próby bez gracza, a pod nimi jedno zdanie o tym, co zdecydowało.", Do("Wróć do prób", |a| a.run.is_none() && a.trials.is_some())),
        s("Zobacz listę prób", "Ta próba jest teraz zdana ręcznie. W zleceniu miasto też ją uzna, dopóki nie zmienisz projektu. Próby, które obroniły się same, nikogo za sterami nie potrzebują.", Read),
    ],
    end: "Nie każdą próbę da się uratować ręcznie. Gdy nie ma skąd wziąć wody, pomaga tylko lepszy projekt. Spróbuj jeszcze fali w BWR: tam liczą się zawory i wozy strażackie.",
};
