use core::default::Default;
use core::option::Option;
use core::option::Option::None;
use core::option::Option::Some;
use core::prelude::rust_2024::derive;

/// Accumulates bytes from a stream until a valid UTF-8 character is formed.
#[derive(Default)]
pub struct Utf8Accumulator {
    buf: [u8; 4],
    len: u8,
    remaining: u8,
}

impl Utf8Accumulator {
    pub const fn new() -> Self {
        Self {
            buf: [0; 4],
            len: 0,
            remaining: 0,
        }
    }

    #[inline]
    fn reset(&mut self) {
        self.remaining = 0;
        self.len = 0;
    }

    /// Feed one byte from the stream. Returns the decoded character once a
    /// complete, valid UTF-8 sequence has been received.
    ///
    /// Invalid input (stray continuation bytes, invalid lead bytes, overlong
    /// encodings, surrogates, code points above U+10FFFF) is dropped.
    #[inline]
    pub fn push(&mut self, byte: u8) -> Option<char> {
        if self.remaining == 0 && byte < 0x80 {
            return Some(byte as char);
        }

        if self.remaining == 0 {
            let leading_ones = (!byte).leading_zeros();
            match leading_ones {
                2 => {
                    // Reject overlong: 0xC0, 0xC1 would encode ASCII in 2 bytes.
                    if byte < 0xC2 {
                        return None;
                    }
                    self.buf[0] = byte;
                    self.len = 1;
                    self.remaining = 1;
                }
                3 => {
                    self.buf[0] = byte;
                    self.len = 1;
                    self.remaining = 2;
                }
                4 => {
                    // Reject out-of-range: > 0xF4 encodes > U+10FFFF.
                    if byte > 0xF4 {
                        return None;
                    }
                    self.buf[0] = byte;
                    self.len = 1;
                    self.remaining = 3;
                }
                _ => {}
            }
            None
        } else {
            // Continuation byte: must be 10xxxxxx.
            if (byte & 0xC0) != 0x80 {
                // Malformed. Reset and reprocess this byte as a potential new lead.
                self.reset();
                return self.push(byte);
            }

            self.buf[self.len as usize] = byte;
            self.len += 1;
            self.remaining -= 1;

            if self.remaining != 0 {
                return None;
            }

            let len = self.len as usize;
            self.reset();

            // Let core do the full validation (overlongs, surrogates, range).
            core::str::from_utf8(&self.buf[..len])
                .ok()
                .and_then(|s| s.chars().next())
        }
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;

    #[test]
    fn utf8_support() {
        let mut acc = Utf8Accumulator::new();
        let expected = "abcکіт世界";
        let mut text: [char; 8] = [' '; 8];
        let mut i = 0;

        for &byte in expected.as_bytes() {
            if let Some(ch) = acc.push(byte) {
                text[i] = ch;
                i += 1;
            }
        }

        assert_eq!(text, ['a', 'b', 'c', 'ک', 'і', 'т', '世', '界']);
    }

    #[test]
    fn ascii() {
        let mut acc = Utf8Accumulator::new();
        assert_eq!(acc.push(b'A'), Some('A'));
        assert_eq!(acc.push(b'z'), Some('z'));
    }

    #[test]
    fn two_byte() {
        // 'ä' = 0xC3 0xA4
        let mut acc = Utf8Accumulator::new();
        assert_eq!(acc.push(0xC3), None);
        assert_eq!(acc.push(0xA4), Some('ä'));
    }

    #[test]
    fn three_byte() {
        // '€' = 0xE2 0x82 0xAC
        let mut acc = Utf8Accumulator::new();
        assert_eq!(acc.push(0xE2), None);
        assert_eq!(acc.push(0x82), None);
        assert_eq!(acc.push(0xAC), Some('€'));
    }

    #[test]
    fn four_byte() {
        // '🦀' = 0xF0 0x9F 0xA6 0x80
        let mut acc = Utf8Accumulator::new();
        assert_eq!(acc.push(0xF0), None);
        assert_eq!(acc.push(0x9F), None);
        assert_eq!(acc.push(0xA6), None);
        assert_eq!(acc.push(0x80), Some('🦀'));
    }

    #[test]
    fn invalid_lead_byte_dropped() {
        let mut acc = Utf8Accumulator::new();
        assert_eq!(acc.push(0x80), None); // stray continuation
        assert_eq!(acc.push(0xFF), None); // invalid
        assert_eq!(acc.push(b'X'), Some('X')); // recovers
    }

    #[test]
    fn overlong_and_surrogate_sequences_rejected() {
        let cases: &[&[u8]] = &[
            &[0xE0, 0x80, 0x80],       // overlong 3-byte NUL
            &[0xE0, 0x9F, 0xBF],       // overlong 3-byte (U+07FF)
            &[0xF0, 0x80, 0x80, 0x80], // overlong 4-byte NUL
            &[0xF0, 0x8F, 0xBF, 0xBF], // overlong 4-byte (U+FFFF)
            &[0xED, 0xA0, 0x80],       // surrogate U+D800
            &[0xF4, 0x90, 0x80, 0x80], // U+110000, out of range
        ];
        for bytes in cases {
            let mut acc = Utf8Accumulator::new();
            for &b in *bytes {
                assert_eq!(acc.push(b), None, "{bytes:02X?}");
            }
            // The accumulator recovers afterwards.
            assert_eq!(acc.push(b'X'), Some('X'));
        }
    }
}
