use eframe::egui::{Event, Key, Modifiers, Ui};

pub fn pressed_exactly(ui: &Ui, modifiers: Modifiers, wanted: Key) -> bool {
    ui.input_mut(|input| {
        let is_it = |event: &Event| {
            matches!(event, Event::Key { key, pressed: true, modifiers: held, .. }
                if *key == wanted && held.matches_exact(modifiers))
        };
        input.events.iter().any(is_it) && input.consume_key(modifiers, wanted)
    })
}

pub fn wants_to_send(ui: &Ui, with_enter: bool) -> bool {
    let held = match with_enter {
        true => Modifiers::NONE,
        false => Modifiers::COMMAND,
    };
    pressed_exactly(ui, held, Key::Enter)
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Context, Id, RawInput, TextEdit};

    use super::*;

    fn typed(with_enter: bool, held: Modifiers) -> (bool, String) {
        let context = Context::default();
        let id = Id::unique("words");
        let (mut sent, mut text) = (false, String::from("a"));
        let enter = Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: held,
        };
        for events in [Vec::new(), Vec::new(), vec![enter]] {
            let input = RawInput {
                events,
                ..RawInput::default()
            };
            let mut out = context.run_ui(input, |ui| {
                sent |= wants_to_send(ui, with_enter);
                let shown = ui.add(TextEdit::multiline(&mut text).id(id));
                shown.request_focus();
            });
            out.textures_delta.clear();
        }
        (sent, text)
    }

    #[test]
    fn shift_and_enter_start_a_new_line() {
        let same = || "a".to_owned();
        let (enter, shift, ctrl) = (Modifiers::NONE, Modifiers::SHIFT, Modifiers::COMMAND);
        assert_eq!(typed(true, enter), (true, same()));
        assert_eq!(typed(true, shift), (false, "a\n".into()));
        assert_eq!(typed(false, enter), (false, "a\n".into()));
        assert_eq!(typed(false, ctrl), (true, same()));
    }
}
