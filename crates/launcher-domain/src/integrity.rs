//! Values that prove a file is the expected one.

use std::fmt;

const SHA1_LENGTH: usize = 20;

/// A SHA-1 digest, as Mojang publishes it for every file.
///
/// SHA-1 is not collision resistant, but it is the only hash Mojang's metadata provides; it
/// detects corruption and is checked together with the closed list of hosts.
///
/// # Examples
///
/// ```
/// use launcher_domain::integrity::Sha1Hex;
///
/// let hash = Sha1Hex::parse("ED5D8789ED29872EA2EF1C348302B0C55E3F3468").unwrap();
/// assert_eq!(hash.to_string(), "ed5d8789ed29872ea2ef1c348302b0c55e3f3468");
/// assert!(Sha1Hex::parse("abc").is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Sha1Hex([u8; SHA1_LENGTH]);

impl Sha1Hex {
    /// Parses 40 hexadecimal digits, in either letter case.
    ///
    /// # Errors
    /// Returns [`Sha1HexError`] when `raw` is not exactly 40 hexadecimal digits.
    pub fn parse(raw: &str) -> Result<Self, Sha1HexError> {
        let digits = raw.as_bytes();
        if digits.len() != SHA1_LENGTH * 2 {
            return Err(Sha1HexError);
        }
        let mut bytes = [0; SHA1_LENGTH];
        for (byte, [high, low]) in bytes.iter_mut().zip(digits.as_chunks::<2>().0) {
            *byte = (hex_value(*high)? << 4) | hex_value(*low)?;
        }
        Ok(Self(bytes))
    }

    /// Wraps a digest computed by a hasher.
    #[must_use]
    pub fn from_bytes(bytes: [u8; SHA1_LENGTH]) -> Self {
        Self(bytes)
    }
}

/// Reads a checksum file published next to an artifact in a Maven repository (`.sha1`).
///
/// Repositories write either the bare digest or the digest followed by the file name
/// (`<digest>  <name>`), with any surrounding whitespace; only the first word counts.
///
/// # Errors
/// Returns [`Sha1HexError`] when the first word is not a SHA-1 digest.
///
/// # Examples
///
/// ```
/// use launcher_domain::integrity::parse_checksum_file;
///
/// let digest = parse_checksum_file("ed5d8789ed29872ea2ef1c348302b0c55e3f3468  a.jar\n");
/// assert!(digest.is_ok());
/// ```
pub fn parse_checksum_file(text: &str) -> Result<Sha1Hex, Sha1HexError> {
    let first_word = text.split_whitespace().next().ok_or(Sha1HexError)?;
    Sha1Hex::parse(first_word)
}

fn hex_value(digit: u8) -> Result<u8, Sha1HexError> {
    match digit {
        b'0'..=b'9' => Ok(digit - b'0'),
        b'a'..=b'f' => Ok(digit - b'a' + 10),
        b'A'..=b'F' => Ok(digit - b'A' + 10),
        _ => Err(Sha1HexError),
    }
}

impl fmt::Display for Sha1Hex {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0
            .iter()
            .try_for_each(|byte| write!(formatter, "{byte:02x}"))
    }
}

/// The text is not a SHA-1 digest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a SHA-1 digest must be exactly 40 hexadecimal digits")]
pub struct Sha1HexError;

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "ed5d8789ed29872ea2ef1c348302b0c55e3f3468";

    #[test]
    fn round_trips_through_text_in_lowercase() {
        assert_eq!(Sha1Hex::parse(SAMPLE).unwrap().to_string(), SAMPLE);
    }

    #[test]
    fn ignores_letter_case_when_comparing() {
        let upper = Sha1Hex::parse(&SAMPLE.to_ascii_uppercase()).unwrap();
        assert_eq!(upper, Sha1Hex::parse(SAMPLE).unwrap());
    }

    #[test]
    fn rejects_the_wrong_length() {
        assert_eq!(Sha1Hex::parse(&SAMPLE[1..]), Err(Sha1HexError));
        assert_eq!(Sha1Hex::parse(""), Err(Sha1HexError));
    }

    #[test]
    fn rejects_non_hexadecimal_digits() {
        let bad = format!("{}g", &SAMPLE[1..]);
        assert_eq!(Sha1Hex::parse(&bad), Err(Sha1HexError));
    }

    #[test]
    fn rejects_multibyte_text_of_the_right_byte_length() {
        let bad = format!("{}é", &SAMPLE[2..]);
        assert_eq!(Sha1Hex::parse(&bad), Err(Sha1HexError));
    }

    #[test]
    fn formats_raw_bytes_with_leading_zeros() {
        let hash = Sha1Hex::from_bytes([0x0a; SHA1_LENGTH]);
        assert_eq!(hash.to_string(), "0a".repeat(SHA1_LENGTH));
    }

    #[test]
    fn reads_a_checksum_file_with_only_the_digest() {
        let digest = parse_checksum_file(&format!(
            "{SAMPLE}
"
        ))
        .unwrap();
        assert_eq!(digest.to_string(), SAMPLE);
    }

    #[test]
    fn reads_a_checksum_file_with_the_file_name() {
        let digest = parse_checksum_file(&format!(
            "  {SAMPLE}  fabric-loader.jar
"
        ))
        .unwrap();
        assert_eq!(digest.to_string(), SAMPLE);
    }

    #[test]
    fn rejects_a_checksum_file_without_a_digest() {
        assert_eq!(parse_checksum_file(""), Err(Sha1HexError));
        assert_eq!(
            parse_checksum_file("<html>not found</html>"),
            Err(Sha1HexError)
        );
    }
}
