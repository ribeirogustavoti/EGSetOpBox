// SPDX-License-Identifier: GPL-3.0-only
//! A stream's text as its add-on gives it, for the stream list (Chat Master D-482, D-489):
//! its lines kept, emoji left out (the box's font has none), spaces squeezed.

/// `text` line by line, without emoji, each line's spaces squeezed and trimmed; lines left
/// empty are dropped.
pub(crate) fn clean(text: &str) -> String {
    (text.lines())
        .map(|line| {
            let kept: String = line.chars().filter(|c| !is_emoji(*c)).collect();
            kept.split_whitespace().collect::<Vec<_>>().join(" ")
        })
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether `c` is an emoji, or a character that only joins or styles one.
fn is_emoji(c: char) -> bool {
    matches!(
        u32::from(c),
        0x1F000..=0x1FAFF // pictographs, flags, symbols
            | 0x2300..=0x23FF // ⌛, ⏳, ⏩ …
            | 0x2600..=0x27BF // ⚙, ☀, ✅ …
            | 0x2B00..=0x2BFF // ⬆, ⭐ …
            | 0xFE00..=0xFE0F // variation selectors
            | 0x200D // zero-width joiner
            | 0x20E3 // keycap
            | 0xE0000..=0xE007F // tags
    )
}

#[cfg(test)]
mod tests;
