#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_is_canonical_and_roundtrips() {
        let cases = [
            ("Ctrl+S", "Ctrl+s"),
            ("ctrl+s", "Ctrl+s"),
            ("Shift+Ctrl+D", "Ctrl+Shift+d"),
            ("Alt F4", "Alt+F4"),
            ("Control+F12", "Ctrl+F12"),
            ("Ctrl+Enter", "Ctrl+Enter"),
            ("Ctrl+ArrowLeft", "Ctrl+ArrowLeft"),
            ("Cmd+K", "Ctrl+k"),
            ("Alt-F4", "Alt+F4"),
            ("Ctrl+-", "Ctrl+-"),
            ("Ctrl++", "Ctrl++"),
            ("Ctrl+Shift+Alt+x", "Ctrl+Shift+Alt+x"),
        ];
        for (input, expected) in cases {
            let combo: Shortcut = input.parse().unwrap();
            assert_eq!(combo.to_string(), expected, "输入 {input}");
            assert_eq!(combo.to_string().parse::<Shortcut>().unwrap(), combo, "幂等解析 {input}");
        }
    }

    #[test]
    fn modifiers_and_key_are_typed() {
        let combo = Shortcut::new(ShortcutKey::Char('d'), true, true, false);
        assert_eq!(combo, Shortcut::CtrlShift(ShortcutKey::Char('d')));
        assert!(combo.ctrl());
        assert!(combo.shift());
        assert!(!combo.alt());
        assert_eq!(combo.key(), &ShortcutKey::Char('d'));
        assert_eq!(combo.to_string(), "Ctrl+Shift+d");
    }

    #[test]
    fn special_keys_are_distinct_from_characters() {
        assert_eq!("Enter".parse::<Shortcut>().unwrap(), Shortcut::Key(ShortcutKey::Enter));
        assert_eq!("F1".parse::<Shortcut>().unwrap(), Shortcut::Key(ShortcutKey::F(1)));
        assert_ne!("Enter".parse::<Shortcut>().unwrap(), "e".parse::<Shortcut>().unwrap());
        assert_eq!("PageUp".parse::<Shortcut>().unwrap(), Shortcut::Key(ShortcutKey::Named("Pageup".into())));
        assert_eq!("Ctrl+Space".parse::<Shortcut>().unwrap(), Shortcut::Ctrl(ShortcutKey::Char(' ')));
        assert_eq!(Shortcut::Ctrl(ShortcutKey::Char(' ')).to_string(), "Ctrl+ ");
    }

    #[test]
    fn invalid_inputs_are_rejected() {
        assert_eq!("".parse::<Shortcut>(), Err(ShortcutParseError::Empty));
        assert_eq!("Ctrl+Shift".parse::<Shortcut>(), Err(ShortcutParseError::MissingKey));
    }
}
