//! What a key can be told to do, and how that is said to the macropad.

/// The order of the drawing: the square row by row, then the knob.
pub const SLOTS: [&str; 7] = ["Top left", "Top right", "Bottom left", "Bottom right", "Turn left", "Press", "Turn right"];
/// The pad numbers its buttons 1 to 4. How to reach the knob over USB is not known, so that stays as it is.
pub const BUTTONS: usize = 4;

/// Which button is where when the pad stands with the knob on top, a quarter turn to the left.
const UPRIGHT: [usize; BUTTONS] = [1, 3, 0, 2];

/// The pad's own number for a place in the drawing.
pub fn button_at(slot: usize, upright: bool) -> usize {
    if upright && slot < BUTTONS { UPRIGHT[slot] } else { slot }
}

/// From the pad's order to that of the drawing.
pub fn seen(pad: &[Action; 7], upright: bool) -> [Action; 7] {
    std::array::from_fn(|slot| pad[button_at(slot, upright)].clone())
}

/// And back.
pub fn stored(seen: &[Action; 7], upright: bool) -> [Action; 7] {
    let mut pad = seen.clone();
    for (slot, a) in seen.iter().enumerate() {
        pad[button_at(slot, upright)] = a.clone();
    }
    pad
}

#[derive(Clone, PartialEq, Debug)]
pub enum Action {
    /// Modifiers and key. A key of 0 is only the modifiers.
    Key(u8, u8),
    Media(u16),
    Click(u8),
    Scroll(i8),
}

pub const NOTHING: Action = Action::Key(0, 0);

/// As the pad came: read off by pressing everything.
pub fn original() -> [Action; 7] {
    use Action::*;
    [Media(0xb6), Media(0xb5), Key(0, 0x49), Media(0xcd), Key(5, 0x51), Media(0xe2), Key(5, 0x52)]
}

/// The pad has one bit for each of these, in the order it describes them.
const BITS: [u16; 10] = [0xea, 0xe9, 0xe2, 0xb5, 0xb6, 0xcd, 0x18a, 0x183, 0x223, 0xb7];
fn bit(usage: u16) -> [u8; 2] {
    BITS.iter().position(|b| *b == usage).map_or(0u16, |i| 1 << i).to_le_bytes()
}

pub const MEDIA: &[(u16, &str)] = &[
    (0xcd, "Play"), (0xb6, "Previous"), (0xb5, "Next"), (0xb7, "Stop"), (0xe2, "Mute"), (0xe9, "Volume up"), (0xea, "Volume down"),
];
pub const MOUSE: &[(Action, &str)] = &[
    (Action::Click(1), "Left click"),
    (Action::Click(2), "Right click"),
    (Action::Click(4), "Middle click"),
    (Action::Scroll(1), "Scroll up"),
    (Action::Scroll(-1), "Scroll down"),
];
pub const KEYS: &[(u8, &str)] = &[
    (4, "A"), (5, "B"), (6, "C"), (7, "D"), (8, "E"), (9, "F"), (10, "G"), (11, "H"), (12, "I"), (13, "J"), (14, "K"), (15, "L"), (16, "M"),
    (17, "N"), (18, "O"), (19, "P"), (20, "Q"), (21, "R"), (22, "S"), (23, "T"), (24, "U"), (25, "V"), (26, "W"), (27, "X"), (28, "Y"), (29, "Z"),
    (30, "1"), (31, "2"), (32, "3"), (33, "4"), (34, "5"), (35, "6"), (36, "7"), (37, "8"), (38, "9"), (39, "0"),
    (0x35, "`"), (0x2d, "-"), (0x2e, "="), (0x2f, "["), (0x30, "]"), (0x31, "\\"), (0x33, ";"), (0x34, "'"), (0x36, ","), (0x37, "."), (0x38, "/"),
    (0x29, "Esc"), (0x2b, "Tab"), (0x2c, "Space"), (0x28, "Enter"), (0x2a, "Backspace"), (0x4c, "Del"), (0x49, "Ins"),
    (0x4a, "Home"), (0x4d, "End"), (0x4b, "PgUp"), (0x4e, "PgDn"), (0x52, "Up"), (0x51, "Down"), (0x50, "Left"), (0x4f, "Right"), (0x46, "PrtSc"),
    (0x3a, "F1"), (0x3b, "F2"), (0x3c, "F3"), (0x3d, "F4"), (0x3e, "F5"), (0x3f, "F6"), (0x40, "F7"), (0x41, "F8"), (0x42, "F9"), (0x43, "F10"), (0x44, "F11"), (0x45, "F12"),
    (0x68, "F13"), (0x69, "F14"), (0x6a, "F15"), (0x6b, "F16"), (0x6c, "F17"), (0x6d, "F18"), (0x6e, "F19"), (0x6f, "F20"),
];
pub const MODS: &[(u8, &str)] = &[(1, "Ctrl"), (2, "Shift"), (4, "Alt"), (8, "Super")];

pub fn chord(mods: u8, key: u8) -> String {
    let mut parts: Vec<&str> = MODS.iter().filter(|m| mods & (m.0 | m.0 << 4) != 0).map(|m| m.1).collect();
    parts.extend(KEYS.iter().find(|k| k.0 == key).map(|k| k.1));
    parts.join("+")
}

impl Action {
    pub fn label(&self) -> String {
        match self {
            Action::Key(0, 0) => "Nothing".into(),
            Action::Key(m, k) => chord(*m, *k),
            Action::Media(u) => MEDIA.iter().find(|m| m.0 == *u).map_or("Media".into(), |m| m.1.into()),
            other => MOUSE.iter().find(|m| m.0 == *other).map_or("Mouse".into(), |m| m.1.into()),
        }
    }

    /// The two messages that store it in a button: number and content, then what kind of content that is.
    /// The second has to follow at once; without it the pad takes the kind that was sent last.
    pub fn messages(&self, button: usize) -> [[u8; 8]; 2] {
        assert!(button < BUTTONS);
        let n = button as u8 + 1;
        let (kind, content) = match self {
            // what the pad then sends as it is: a keyboard report; modifiers and a mouse report; a media report
            Action::Key(m, k) => (0, [n, *m, 0, *k, 0, 0, 0, 0]),
            Action::Click(b) => (1, [n, 0, *b, 0, 0, 0, 0, 0]),
            Action::Scroll(w) => (1, [n, 0, 0, 0, 0, *w as u8, 0, 0]),
            Action::Media(u) => (2, [n, bit(*u)[0], bit(*u)[1], 0, 0, 0, 0, 0]),
        };
        [content, [kind, 0, 0, 0, 0, 0, 0, 0]]
    }

    /// Whether this is how a press of it looks, coming in on one of the pad's interfaces.
    pub fn sends(&self, interface: i32, report: &[u8]) -> bool {
        if report.iter().all(|b| *b == 0) {
            return false; // a release
        }
        match (self, interface) {
            (Action::Key(m, k), 0) => report.len() >= 3 && report[0] == *m && report[2] == *k,
            (Action::Click(b), 2) => report.first() == Some(b),
            (Action::Scroll(n), 2) => report.get(3) == Some(&(*n as u8)),
            (Action::Media(u), 3) => report.starts_with(&bit(*u)),
            _ => false,
        }
    }

    fn write(&self) -> String {
        match self {
            Action::Key(m, k) => format!("key {m} {k}"),
            Action::Media(u) => format!("media {u}"),
            Action::Click(b) => format!("click {b}"),
            Action::Scroll(n) => format!("scroll {n}"),
        }
    }

    fn read(line: &str) -> Option<Self> {
        let mut w = line.split_whitespace();
        Some(match w.next()? {
            "key" => Action::Key(w.next()?.parse().ok()?, w.next()?.parse().ok()?),
            "media" => Action::Media(w.next()?.parse().ok()?),
            "click" => Action::Click(w.next()?.parse().ok()?),
            "scroll" => Action::Scroll(w.next()?.parse().ok()?),
            _ => return None,
        })
    }
}

pub fn write_all(a: &[Action; 7], upright: bool) -> String {
    let keys: String = a.iter().map(|a| a.write() + "\n").collect();
    keys + if upright { "upright\n" } else { "" }
}

pub fn read_all(text: &str) -> Option<([Action; 7], bool)> {
    let (keys, upright) = text.strip_suffix("upright\n").map_or((text, false), |t| (t, true));
    Some((keys.lines().map(Action::read).collect::<Option<Vec<_>>>()?.try_into().ok()?, upright))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_are_the_ones_the_pad_took() {
        // sent to the real one on 2026-12-26, which then sent Previous and Insert
        assert_eq!(Action::Media(0xb6).messages(0), [[1, 0x10, 0, 0, 0, 0, 0, 0], [2, 0, 0, 0, 0, 0, 0, 0]]);
        assert_eq!(Action::Key(0, 0x49).messages(2), [[3, 0, 0, 0x49, 0, 0, 0, 0], [0; 8]]);
        // it sent Ctrl and a left click after [1 1 1], [1]
        assert_eq!(Action::Click(1).messages(0), [[1, 0, 1, 0, 0, 0, 0, 0], [1, 0, 0, 0, 0, 0, 0, 0]]);
        assert!(MEDIA.iter().all(|m| bit(m.0) != [0, 0]));
    }

    #[test]
    fn kept_and_read_again() {
        let mut a = original();
        (a[0], a[1], a[2], a[3]) = (NOTHING, Action::Click(4), Action::Scroll(-1), Action::Key(1, 6));
        for upright in [false, true] {
            assert_eq!(read_all(&write_all(&a, upright)), Some((a.clone(), upright)));
        }
        assert!(read_all("key 1").is_none() && read_all("").is_none());
        assert_eq!((a[0].label(), a[3].label()), ("Nothing".into(), "Ctrl+C".into()));
    }

    #[test]
    fn standing_up_keeps_the_places() {
        // Lying, the knob is on the right: 1 2 (o) over 3 4. Standing, 2 4 are next to it and 1 3 at the bottom.
        assert_eq!([0, 1, 2, 3].map(|s| button_at(s, true)), [1, 3, 0, 2]);
        let a = original();
        let pad = stored(&a, true);
        assert_eq!((&pad[1], &pad[3], &pad[0], &pad[2]), (&a[0], &a[1], &a[2], &a[3]));
        assert_eq!(pad[4..], a[4..]);
        assert_eq!((seen(&pad, true), stored(&a, false)), (a.clone(), a));
    }

    #[test]
    fn recognises_what_was_recorded() {
        let a = original();
        let hit = |i, r: &[u8]| a.iter().position(|a| a.sends(i, r));
        assert_eq!(hit(0, &[0, 0, 0x49, 0, 0, 0, 0, 0]), Some(2));
        assert_eq!([0x10, 8, 0x20, 4].map(|b| hit(3, &[b, 0, 0, 0])), [Some(0), Some(1), Some(3), Some(5)]);
        assert_eq!([0x51, 0x52].map(|k| hit(0, &[5, 0, k, 0, 0, 0, 0, 0])), [Some(4), Some(6)]);
        assert!(Action::Media(0xb7).sends(3, &[0, 2, 0, 0]));
        assert!((0..4).all(|i| hit(i, &[0; 8]).is_none() && !NOTHING.sends(i, &[0; 8])));
    }
}
