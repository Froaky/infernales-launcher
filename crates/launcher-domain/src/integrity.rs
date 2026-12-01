//! Values that prove a file is the expected one.

use std::fmt;

const SHA1_LENGTH: usize = 20;
const SHA512_LENGTH: usize = 64;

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
        parse_hex(raw).map(Self).ok_or(Sha1HexError)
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

/// Reads exactly `2 * N` hexadecimal digits, in either letter case.
fn parse_hex<const N: usize>(raw: &str) -> Option<[u8; N]> {
    let digits = raw.as_bytes();
    if digits.len() != N * 2 {
        return None;
    }
    let mut bytes = [0; N];
    for (byte, [high, low]) in bytes.iter_mut().zip(digits.as_chunks::<2>().0) {
        *byte = (hex_value(*high)? << 4) | hex_value(*low)?;
    }
    Some(bytes)
}

fn hex_value(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        b'A'..=b'F' => Some(digit - b'A' + 10),
        _ => None,
    }
}

/// A digest of either algorithm: what a file was found to be, or what it must be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Digest {
    /// SHA-1, what Mojang publishes.
    Sha1(Sha1Hex),
    /// SHA-512, what Modrinth publishes.
    Sha512(Sha512Hex),
}

/// A SHA-512 digest, as Modrinth publishes it next to every file.
///
/// Much stronger than SHA-1: it is what Infernales checks for mods, together with the size.
///
/// # Examples
///
/// ```
/// use launcher_domain::integrity::Sha512Hex;
///
/// let raw = "cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce".to_owned()
///     + "47d0d13c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e";
/// assert_eq!(Sha512Hex::parse(&raw).unwrap().to_string(), raw);
/// assert!(Sha512Hex::parse("abc").is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Sha512Hex([u8; SHA512_LENGTH]);

impl Sha512Hex {
    /// Parses 128 hexadecimal digits, in either letter case.
    ///
    /// # Errors
    /// Returns [`Sha512HexError`] when `raw` is not exactly 128 hexadecimal digits.
    pub fn parse(raw: &str) -> Result<Self, Sha512HexError> {
        parse_hex(raw).map(Self).ok_or(Sha512HexError)
    }

    /// Wraps a digest computed by a hasher.
    #[must_use]
    pub fn from_bytes(bytes: [u8; SHA512_LENGTH]) -> Self {
        Self(bytes)
    }
}

impl fmt::Display for Sha512Hex {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0
            .iter()
            .try_for_each(|byte| write!(formatter, "{byte:02x}"))
    }
}

/// The text is not a SHA-512 digest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a SHA-512 digest must be exactly 128 hexadecimal digits")]
pub struct Sha512HexError;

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

    const SAMPLE_512: &str = "cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce47d0d13c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e";

    #[test]
    fn round_trips_a_sha512_digest_through_text_in_lowercase() {
        let digest = Sha512Hex::parse(&SAMPLE_512.to_ascii_uppercase()).unwrap();
        assert_eq!(digest.to_string(), SAMPLE_512);
        assert_eq!(digest, Sha512Hex::parse(SAMPLE_512).unwrap());
    }

    #[test]
    fn rejects_a_sha512_digest_of_the_wrong_length_or_alphabet() {
        assert_eq!(Sha512Hex::parse(SAMPLE), Err(Sha512HexError));
        assert_eq!(Sha512Hex::parse(&SAMPLE_512[1..]), Err(Sha512HexError));
        assert_eq!(
            Sha512Hex::parse(&format!("{SAMPLE_512}0")),
            Err(Sha512HexError)
        );
        let bad = format!("g{}", &SAMPLE_512[1..]);
        assert_eq!(Sha512Hex::parse(&bad), Err(Sha512HexError));
        let multibyte = format!("{}é", &SAMPLE_512[2..]);
        assert_eq!(Sha512Hex::parse(&multibyte), Err(Sha512HexError));
    }

    #[test]
    fn formats_raw_sha512_bytes_with_leading_zeros() {
        let digest = Sha512Hex::from_bytes([0x0a; SHA512_LENGTH]);
        assert_eq!(digest.to_string(), "0a".repeat(SHA512_LENGTH));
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
