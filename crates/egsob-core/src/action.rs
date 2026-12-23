// SPDX-License-Identifier: GPL-3.0-only
//! What the viewer asks for, whatever the input: keyboard, TV remote or mouse
//! (Chat Master D-247, D-248, D-308, D-311, D-437, D-442, D-453).

/// One request from the viewer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Arrow up.
    Up,
    /// Arrow down.
    Down,
    /// Arrow left.
    Left,
    /// Arrow right.
    Right,
    /// OK, select or Enter.
    Ok,
    /// Back, exit or Escape.
    Back,
    /// Pause when playing, play when paused.
    PlayPause,
    /// Play.
    Play,
    /// Pause.
    Pause,
    /// Stop.
    Stop,
    /// Fast forward.
    FastForward,
    /// Rewind.
    Rewind,
    /// Channel up.
    ChannelUp,
    /// Channel down.
    ChannelDown,
    /// A number key, 0–9.
    Digit(u8),
    /// Mark or unmark the focused channel as a favourite (the yellow key).
    Favourite,
    /// Open or close the guide grid (the Guide key).
    Guide,
    /// Back to the channel that played before (the Previous channel key, D-437).
    PreviousChannel,
    /// Show the OSD (the Info key, D-437).
    Info,
    /// Open the options over the video: subtitles and sound (the Options key, D-442).
    Options,
    /// Open the subtitles' list over the video (the Subtitles key, D-453).
    Subtitles,
    /// Open the sound options over the video: audio track and output (the AUDIO key, D-453).
    Audio,
}

impl Action {
    /// The action's name for the journal (Chat Master D-436), in lowercase words:
    /// `ok`, `channel up`, `digit 4`.
    #[must_use]
    pub fn name(self) -> String {
        let mut name = String::new();
        for letter in format!("{self:?}").chars() {
            match letter {
                '(' => name.push(' '),
                ')' => {}
                letter if letter.is_uppercase() && !name.is_empty() => {
                    name.push(' ');
                    name.extend(letter.to_lowercase());
                }
                letter => name.extend(letter.to_lowercase()),
            }
        }
        name
    }

    /// The action of a remote key's CEC user control code, or `None` for a key the box does
    /// not use (D-248).
    #[must_use]
    pub fn from_cec_key(code: u8) -> Option<Self> {
        let action = match code {
            0x00 => Self::Ok,
            0x01 => Self::Up,
            0x02 => Self::Down,
            0x03 => Self::Left,
            0x04 => Self::Right,
            0x0d => Self::Back,
            0x20..=0x29 => Self::Digit(code - 0x20),
            0x30 => Self::ChannelUp,
            0x31 => Self::ChannelDown,
            0x32 => Self::PreviousChannel,
            0x33 => Self::Audio,
            0x35 => Self::Info,
            0x44 => Self::Play,
            0x45 => Self::Stop,
            0x46 => Self::Pause,
            0x48 => Self::Rewind,
            0x49 => Self::FastForward,
            0x51 => Self::Subtitles,
            0x53 => Self::Guide,
            0x74 => Self::Favourite,
            _ => return None,
        };
        Some(action)
    }
}
