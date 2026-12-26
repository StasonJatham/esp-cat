use crate::animation::{BoundedText, BubbleState, V2_BUBBLE_TYPE_TOKENS, token_id};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Speech {
    pub touch: bool,
    kind: u8,
    text: BoundedText<24>,
}

impl Speech {
    pub(super) fn parse(raw: &str) -> Option<(Self, &str)> {
        let (payload, rest) = raw.split_once('.')?;
        let (flags, encoded) = payload.split_at_checked(1)?;
        let flag = match flags.as_bytes() {
            [v @ b'0'..=b'3'] => *v - b'0',
            _ => return None,
        };
        let (buf, len) = crate::notice::decode_hex::<24>(encoded)?;
        let value = core::str::from_utf8(&buf[..len]).ok()?;
        if value
            .split_once('\n')
            .is_some_and(|(_, last)| last.len() > 16)
            || value.matches('\n').count() > 1
            || value.split('\n').any(|line| {
                line.trim().is_empty()
                    || !line.chars().all(|c| crate::notice::glyph_id(c).is_some())
            })
        {
            return None;
        }
        let kind = token_id(
            V2_BUBBLE_TYPE_TOKENS,
            if flag & 1 == 1 { "thought" } else { "speech" },
        )?;
        Some((
            Self {
                touch: flag & 2 == 2,
                kind,
                text: BoundedText::try_from_str(value)?,
            },
            rest,
        ))
    }

    pub(crate) fn bubble(self) -> BubbleState {
        let (first, last) = self
            .text
            .as_str()
            .split_once('\n')
            .unwrap_or((self.text.as_str(), ""));
        BubbleState {
            kind: self.kind,
            text: BoundedText::try_from_str(first).unwrap_or_else(BoundedText::empty),
            secondary: BoundedText::try_from_str(last).unwrap_or_else(BoundedText::empty),
            ..BubbleState::none()
        }
    }
}
