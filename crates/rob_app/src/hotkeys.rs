use egui::{Key, Modifiers};

/// Parsed hotkey binding consisting of optional modifiers and a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyBinding {
    pub modifiers: Modifiers,
    pub key: Key,
}

impl KeyBinding {
    pub fn parse(spec: &str) -> Option<Self> {
        let mut modifiers = Modifiers::NONE;
        let mut key_part: Option<&str> = None;

        for token in spec.split('+').map(str::trim).filter(|s| !s.is_empty()) {
            match token.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => modifiers.ctrl = true,
                "shift" => modifiers.shift = true,
                "alt" => modifiers.alt = true,
                _ => key_part = Some(token),
            }
        }

        let key = parse_key(key_part?)?;
        Some(Self { modifiers, key })
    }

    pub fn is_pressed(self, input: &egui::InputState) -> bool {
        input.modifiers.matches_exact(self.modifiers) && input.key_pressed(self.key)
    }
}

fn parse_key(name: &str) -> Option<Key> {
    match name.to_ascii_uppercase().as_str() {
        "HOME" => Some(Key::Home),
        "INSERT" => Some(Key::Insert),
        "END" => Some(Key::End),
        "TAB" => Some(Key::Tab),
        "F1" => Some(Key::F1),
        "F2" => Some(Key::F2),
        "F3" => Some(Key::F3),
        "F4" => Some(Key::F4),
        "F5" => Some(Key::F5),
        "F6" => Some(Key::F6),
        "F7" => Some(Key::F7),
        "F8" => Some(Key::F8),
        "F9" => Some(Key::F9),
        "F10" => Some(Key::F10),
        "F11" => Some(Key::F11),
        "F12" => Some(Key::F12),
        "A" => Some(Key::A),
        "B" => Some(Key::B),
        "C" => Some(Key::C),
        "D" => Some(Key::D),
        "E" => Some(Key::E),
        "F" => Some(Key::F),
        "G" => Some(Key::G),
        "H" => Some(Key::H),
        "I" => Some(Key::I),
        "J" => Some(Key::J),
        "K" => Some(Key::K),
        "L" => Some(Key::L),
        "M" => Some(Key::M),
        "N" => Some(Key::N),
        "O" => Some(Key::O),
        "P" => Some(Key::P),
        "Q" => Some(Key::Q),
        "R" => Some(Key::R),
        "S" => Some(Key::S),
        "T" => Some(Key::T),
        "U" => Some(Key::U),
        "V" => Some(Key::V),
        "W" => Some(Key::W),
        "X" => Some(Key::X),
        "Y" => Some(Key::Y),
        "Z" => Some(Key::Z),
        "0" => Some(Key::Num0),
        "1" => Some(Key::Num1),
        "2" => Some(Key::Num2),
        "3" => Some(Key::Num3),
        "4" => Some(Key::Num4),
        "5" => Some(Key::Num5),
        "6" => Some(Key::Num6),
        "7" => Some(Key::Num7),
        "8" => Some(Key::Num8),
        "9" => Some(Key::Num9),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_function_and_modified_keys() {
        let f1 = KeyBinding::parse("F1").unwrap();
        assert_eq!(f1.key, Key::F1);
        assert_eq!(f1.modifiers, Modifiers::NONE);

        let ctrl_r = KeyBinding::parse("Ctrl+R").unwrap();
        assert_eq!(ctrl_r.key, Key::R);
        assert!(ctrl_r.modifiers.ctrl);
    }
}
