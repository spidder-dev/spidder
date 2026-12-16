//! Places in a file. spidder counts lines and columns from 1, and columns
//! in characters. An editor counts both from 0, and columns in UTF-16 code
//! units unless it agrees to count characters too. The two differ after an
//! emoji or any other character outside the Basic Multilingual Plane.

/// How the editor counts columns, agreed when it connects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Encoding {
    Utf16,
    /// Characters, as spidder counts them.
    Utf32,
}

impl Encoding {
    /// Characters if the editor offers them, else UTF-16, which every
    /// editor understands.
    pub(super) fn choose(offered: &[&str]) -> Encoding {
        if offered.contains(&"utf-32") { Encoding::Utf32 } else { Encoding::Utf16 }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Encoding::Utf16 => "utf-16",
            Encoding::Utf32 => "utf-32",
        }
    }

    fn width(self, character: char) -> u32 {
        match self {
            Encoding::Utf16 => character.len_utf16() as u32,
            Encoding::Utf32 => 1,
        }
    }

    /// How wide `text` is.
    pub(super) fn len(self, text: &str) -> u32 {
        text.chars().map(|character| self.width(character)).sum()
    }
}

/// The editor's column for spidder's 1-based character `column` in `line`.
/// Past the end of the line, as far past it as asked.
pub(super) fn column(line: &str, column: usize, encoding: Encoding) -> u32 {
    let mut units = 0;
    let mut characters = 1;
    for character in line.chars() {
        if characters >= column {
            return units;
        }
        units += encoding.width(character);
        characters += 1;
    }
    units + column.saturating_sub(characters) as u32
}

/// The byte offset in `text` of the editor's `line` and `character`, if
/// the text has that place.
pub(super) fn offset(text: &str, line: u32, character: u32, encoding: Encoding) -> Option<usize> {
    let mut start = 0;
    for _ in 0..line {
        start += text[start..].find('\n')? + 1;
    }
    let end = text[start..].find('\n').map_or(text.len(), |length| start + length);
    let mut units = 0;
    for (index, at) in text[start..end].char_indices() {
        if units >= character {
            return (units == character).then_some(start + index);
        }
        units += encoding.width(at);
    }
    (units == character).then_some(end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_count_utf16_units_unless_characters_are_agreed() {
        // `🕷` is one character and two UTF-16 units.
        let line = r#"p("🕷 {coutn}")"#;
        let coutn = line.chars().position(|c| c == 'c').unwrap() + 1;
        assert_eq!(column(line, coutn, Encoding::Utf32), coutn as u32 - 1);
        assert_eq!(column(line, coutn, Encoding::Utf16), coutn as u32);
        assert_eq!(column("ab", 1, Encoding::Utf16), 0);
        // Past the end of the line.
        assert_eq!(column("ab", 5, Encoding::Utf16), 4);
        assert_eq!(Encoding::Utf16.len("🕷a"), 3);
        assert_eq!(Encoding::Utf32.len("🕷a"), 2);
    }

    #[test]
    fn offsets_find_the_byte_for_a_place() {
        let text = "one\r\n🕷 two\nthree";
        assert_eq!(offset(text, 0, 0, Encoding::Utf16), Some(0));
        assert_eq!(offset(text, 1, 3, Encoding::Utf16).map(|at| &text[at..at + 3]), Some("two"));
        assert_eq!(offset(text, 1, 2, Encoding::Utf32).map(|at| &text[at..at + 3]), Some("two"));
        // Inside the emoji, which is no place.
        assert_eq!(offset(text, 1, 1, Encoding::Utf16), None);
        assert_eq!(offset(text, 2, 5, Encoding::Utf16), Some(text.len()));
        assert_eq!(offset(text, 2, 6, Encoding::Utf16), None);
        assert_eq!(offset(text, 3, 0, Encoding::Utf16), None);
        assert_eq!(Encoding::choose(&["utf-8", "utf-32", "utf-16"]), Encoding::Utf32);
        assert_eq!(Encoding::choose(&[]), Encoding::Utf16);
    }
}
