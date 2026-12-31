//! Przycisk Wstecz telefonu: zamyka to, co jest na wierzchu, a gdy niczego juz nie ma, wraca do listy projektow.
//! Strona pyta o to po kazdym cofnieciu (web/vr/wstecz.js).

use super::*;

impl App {
    /// Jeden krok wstecz. `false`: gracz jest juz na samym poczatku, wiec nastepne cofniecie wyjdzie z gry.
    pub fn step_back(&mut self) -> bool {
        // Lista otwarta przyciskiem lezy na projekcie, wiec cofniecie do niego wraca; ta, do ktorej doprowadzilo cofanie, jest poczatkiem.
        let over = std::mem::take(&mut self.over);
        if self.note.take().is_some() || std::mem::take(&mut self.naming) { self.over = over }
        else if self.menu {
            if self.offer.take().is_some() { (self.scroll[2], self.over) = (0.0, over) }
            else if over { self.menu = false }
            else {
                self.say(tr("Naciśnij Wstecz jeszcze raz, żeby wyjść z gry."));
                return false;
            }
        }
        else if self.rules { self.automation(false) }
        else if self.breaking { self.breaking = false }
        else if self.trace.take().is_some() {}
        else if self.tool != Tool::Select { self.tool = Tool::Select }
        else if self.drawer.take().is_some() {}
        else if self.keeper { self.keeper = false }
        else if self.small && self.alarmed && self.siren.is_some() { self.alarmed = false }
        else if self.trials.take().is_some() {}
        else if self.deep_wanted() { self.see(deep::Eye::Flat) }
        else if self.chosen.take().is_some() {}
        // Lekcja ma zakladke, wiec z listy da sie do niej wrocic.
        else if self.lesson.is_some() { self.menu = true }
        else if self.in_hall() { self.enter(false) }
        else if self.judged() { (self.run, self.fit, self.menu) = (None, true, true) }
        else if self.run.is_some() { if self.forsake() { (self.run, self.fit) = (None, true) } }
        else { self.menu = true }
        true
    }
}
