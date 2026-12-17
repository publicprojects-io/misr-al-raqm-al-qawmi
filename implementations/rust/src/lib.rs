//! # National Number — Egypt
//!
//! Validate the National Number of Egypt (الرقم القومي (Al-Raqm Al-Qawmi)).
//!
//! Fourteen digits. The first digit encodes century of birth (2 for 1900-1999, 3 for 2000-2099);
//! the next six encode date of birth (YYMMDD); the next two encode governorate of
//! birth/registration; the next four are a serial number whose own parity encodes sex (odd male,
//! even female); the fourteenth digit is a check digit.
//!
//! **Where to find it:** Printed on the Egyptian National Identity Card (بطاقة الرقم القومي) issued
//! by Egypt's Civil Status Organization, and required for both public and private health-insurance
//! and healthcare-facility registration.
//!
//! |  |  |
//! |---|---|
//! | Country | Egypt (مصر (Miṣr)), ISO 3166 code `EG` |
//! | Identifier | National Number |
//! | Native name | الرقم القومي (Al-Raqm Al-Qawmi) |
//! | Check digit | none published; format rules only |
//! | Errors this crate can report | [`Error::Characters`], [`Error::Length`], [`Error::Structure`], [`Error::Date`] |
//!
//! ## Format
//!
//! Fourteen digits. The first digit encodes century of birth (2 for 1900-1999, 3 for 2000-2099);
//! the next six encode date of birth (YYMMDD); the next two encode governorate of
//! birth/registration; the next four are a serial number whose own parity encodes sex (odd male,
//! even female); the fourteenth digit is a check digit.
//!
//! ## Validation rules
//!
//! Fourteen digits: a century digit (2 for the 1900s, 3 for the 2000s), YYMMDD, a two-digit
//! governorate code, a four-digit serial and a final digit. The check-digit algorithm is not
//! published, so the century, the date and the governorate are checked.
//!
//! The rules are tried in order and the first one broken is reported:
//!
//! - [`Error::Characters`]: a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol.
//! - [`Error::Length`]: too few or too many characters once separators are removed.
//! - [`Error::Structure`]: a rule of the scheme is broken, such as an unassigned prefix, a reserved block, a region code that does not exist, or a serial that is never issued.
//! - [`Error::Date`]: the embedded date of birth is not a real calendar date.
//!
//! A string that breaks a rule is invalid data, so it is reported, never repaired: nothing is
//! trimmed to length, padded, re-cased or guessed. A value that passes is well formed; it does not
//! prove that the identifier was issued, or that it belongs to the person presenting it.
//!
//! ## Normalization
//!
//! The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched.
//! See [`compact`].
//!
//! ## Quick start
//!
//! ```
//! use misr_al_raqm_al_qawmi::{is_valid, validate, Error};
//!
//! assert_eq!(validate("29001011234567"), Ok(()));
//! assert!(is_valid("29001011234567"));
//! assert_eq!(validate("§9001011234567"), Err(Error::Characters));
//! ```
//!
//! ## Handling errors
//!
//! Every [`Error`] variant names the rule that failed, so a form can say exactly what is wrong.
//!
//! ```
//! use misr_al_raqm_al_qawmi::{validate, Error};
//!
//! match validate("29001011234567") {
//!     Ok(()) => println!("valid"),
//!     Err(Error::Characters) => println!("characters: {error_text}", error_text = Error::Characters),
//!     Err(Error::Length) => println!("length: {error_text}", error_text = Error::Length),
//!     Err(Error::Structure) => println!("structure: {error_text}", error_text = Error::Structure),
//!     Err(Error::Date) => println!("date: {error_text}", error_text = Error::Date),
//!     Err(other) => println!("invalid: {other}"),
//! }
//! ```
//!
//! ## Keeping a validated value
//!
//! [`MisrAlRaqmAlQawmi`] holds an identifier that has passed [`validate`], in its [`compact`] form,
//! so code that
//! receives one never needs to validate it again.
//!
//! ```
//! use misr_al_raqm_al_qawmi::MisrAlRaqmAlQawmi;
//!
//! let id: MisrAlRaqmAlQawmi = "29001011234567".parse()?;
//! assert_eq!(id.as_str(), "29001011234567");
//! # Ok::<(), misr_al_raqm_al_qawmi::Error>(())
//! ```
//!
//! ## Worked examples
//!
//! ```
//! use misr_al_raqm_al_qawmi::{validate, Error};
//!
//! assert_eq!(validate("29001011234567"), Ok(()));
//! assert_eq!(validate("19001011234567"), Err(Error::Structure));
//! assert_eq!(validate("29002301234567"), Err(Error::Date));
//! assert_eq!(validate("29001019934567"), Err(Error::Structure));
//! assert_eq!(validate("2900101123456"), Err(Error::Length));
//! assert_eq!(validate("§9001011234567"), Err(Error::Characters));
//! ```
//!
//! ## Privacy
//!
//! A national identifier is personal data. Validate it where it is entered, store it only where
//! it is needed, and keep it out of logs, URLs and error messages. This crate never logs, stores or
//! transmits anything; [`Error`] values carry no part of the input.
//!
//! ## Specification
//!
//! The contract this crate implements, with every rule and worked example, is in `spec/index.md`
//! in the crate's source. The spec is the source of truth: a change to a rule changes the spec,
//! the code, this documentation and the tests together.
//!
//! ## References
//!
//! - [Egyptian National Identity Card](https://en.wikipedia.org/wiki/Egyptian_National_Identity_Card)
//! - Lily Design System `misr-al-raqm-al-qawmi-input` and `misr-al-raqm-al-qawmi-view` components, whose documented format
//!   and validator this crate follows.
//!
#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![deny(clippy::pedantic)]

use core::fmt;
use core::str::FromStr;

/// Why an identifier failed validation: which rule it broke.
///
/// [`validate`] reports the first rule broken. The variants are the same in every identifier
/// crate of this family, so code that handles several identifiers can treat their errors alike.
/// An `Error` carries no part of the rejected input, so it is safe to log.
///
/// # Examples
///
/// ```
/// use misr_al_raqm_al_qawmi::{validate, Error};
///
/// let error = validate("§9001011234567").unwrap_err();
/// assert_eq!(error, Error::Characters);
/// assert_eq!(error.to_string(), "characters that cannot appear in this identifier");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Error {
    /// Characters that cannot appear in this identifier. This crate reports it for a character
    /// outside the identifier's alphabet, such as a letter where only digits belong, a lower-case
    /// letter, or a symbol.
    ///
    /// ```
    /// assert_eq!(misr_al_raqm_al_qawmi::validate("§9001011234567"), Err(misr_al_raqm_al_qawmi::Error::Characters));
    /// ```
    Characters,

    /// The wrong number of characters. This crate reports it for too few or too many characters
    /// once separators are removed.
    ///
    /// ```
    /// assert_eq!(misr_al_raqm_al_qawmi::validate("2900101123456"), Err(misr_al_raqm_al_qawmi::Error::Length));
    /// ```
    Length,

    /// The check digit or check letter does not match. This identifier's rules never report this
    /// variant; it exists so that every identifier crate has the same error type.
    Checksum,

    /// An embedded date of birth that is not a real calendar date. This crate reports it for the
    /// embedded date of birth is not a real calendar date.
    ///
    /// ```
    /// assert_eq!(misr_al_raqm_al_qawmi::validate("29002301234567"), Err(misr_al_raqm_al_qawmi::Error::Date));
    /// ```
    Date,

    /// Another structural rule of the scheme (an unassigned prefix, a reserved block, an impossible
    /// serial). This crate reports it for a rule of the scheme is broken, such as an unassigned
    /// prefix, a reserved block, a region code that does not exist, or a serial that is never
    /// issued.
    ///
    /// ```
    /// assert_eq!(misr_al_raqm_al_qawmi::validate("19001011234567"), Err(misr_al_raqm_al_qawmi::Error::Structure));
    /// ```
    Structure,
}

/// Writes a short lower-case description of the rule that failed, suitable for a log line or
/// as the basis of a user-facing message.
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Characters => "characters that cannot appear in this identifier",
            Self::Length => "the wrong number of characters",
            Self::Checksum => "the check digit or check letter does not match",
            Self::Date => "an embedded date that is not a real calendar date",
            Self::Structure => "a structural rule of the scheme is broken",
        })
    }
}

/// `Error` is a standard error, so it works with `?`, `Box<dyn std::error::Error>` and error
/// reporting crates.
impl std::error::Error for Error {}

/// Short alias used by the validator below, so that each rule reads `Err(E::Checksum)`.
type E = Error;

/// Validates a National Number (Egypt).
///
/// Fourteen digits: a century digit (2 for the 1900s, 3 for the 2000s), YYMMDD, a two-digit
/// governorate code, a four-digit serial and a final digit. The check-digit algorithm is not
/// published, so the century, the date and the governorate are checked.
///
/// The value is first reduced to its [`compact`] form; the rules then run in order and the
/// first one broken is returned.
///
/// # Arguments
///
/// * `value` — the identifier as typed or stored, with or without separators.
///
/// # Returns
///
/// `Ok(())` when every rule passes. A passing value is well formed; it is not proof that the
/// identifier was issued.
///
/// # Errors
///
/// - [`Error::Characters`]: a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol.
/// - [`Error::Length`]: too few or too many characters once separators are removed.
/// - [`Error::Structure`]: a rule of the scheme is broken, such as an unassigned prefix, a reserved block, a region code that does not exist, or a serial that is never issued.
/// - [`Error::Date`]: the embedded date of birth is not a real calendar date.
///
/// # Examples
///
/// ```
/// use misr_al_raqm_al_qawmi::{validate, Error};
///
/// assert_eq!(validate("29001011234567"), Ok(()));
/// assert_eq!(validate("§9001011234567"), Err(Error::Characters));
/// ```
pub fn validate(value: &str) -> Result<(), Error> {
    // Separators are removed first, then the identifier's own rules run on what remains.
    validate_compact(&compact(value))
}

/// True when [`validate`] accepts the identifier.
///
/// Use it where only a yes or no is needed, such as filtering a list; use [`validate`] when the
/// reason for a rejection matters.
///
/// # Examples
///
/// ```
/// use misr_al_raqm_al_qawmi::is_valid;
///
/// assert!(is_valid("29001011234567"));
/// assert!(!is_valid(""));
/// ```
#[must_use]
pub fn is_valid(value: &str) -> bool {
    validate(value).is_ok()
}

/// A National Number (Egypt) that has passed [`validate`], held in its
/// [`compact`] form.
///
/// The only ways to make one are [`MisrAlRaqmAlQawmi::parse`], [`str::parse`] and [`TryFrom<&str>`], and each
/// validates first, so holding a `MisrAlRaqmAlQawmi` proves the value is well formed. Equality, ordering
/// and hashing use the compact form, so two spellings of the same identifier compare equal.
///
/// # Examples
///
/// ```
/// use misr_al_raqm_al_qawmi::MisrAlRaqmAlQawmi;
///
/// let id: MisrAlRaqmAlQawmi = "29001011234567".parse()?;
/// assert_eq!(id.as_str(), "29001011234567");
/// assert_eq!(id.to_string(), "29001011234567");
/// # Ok::<(), misr_al_raqm_al_qawmi::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MisrAlRaqmAlQawmi(String);

impl MisrAlRaqmAlQawmi {
    /// Validates the identifier and keeps its [`compact`] form.
    ///
    /// # Errors
    ///
    /// The first rule the identifier breaks, as an [`Error`]; see [`validate`].
    ///
    /// # Examples
    ///
    /// ```
    /// use misr_al_raqm_al_qawmi::{MisrAlRaqmAlQawmi, Error};
    ///
    /// assert!(MisrAlRaqmAlQawmi::parse("29001011234567").is_ok());
    /// assert_eq!(MisrAlRaqmAlQawmi::parse("§9001011234567"), Err(Error::Characters));
    /// ```
    pub fn parse(value: &str) -> Result<Self, Error> {
        let normalized = compact(value);
        validate_compact(&normalized)?;
        Ok(Self(normalized))
    }

    /// The identifier in its [`compact`] form.
    ///
    /// # Examples
    ///
    /// ```
    /// let id = misr_al_raqm_al_qawmi::MisrAlRaqmAlQawmi::parse("29001011234567").unwrap();
    /// assert_eq!(id.as_str(), "29001011234567");
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The identifier in its [`compact`] form, as an owned string.
    ///
    /// # Examples
    ///
    /// ```
    /// let id = misr_al_raqm_al_qawmi::MisrAlRaqmAlQawmi::parse("29001011234567").unwrap();
    /// assert_eq!(id.into_string(), "29001011234567");
    /// ```
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

/// Parses with [`MisrAlRaqmAlQawmi::parse`], so `"...".parse::<MisrAlRaqmAlQawmi>()` validates.
impl FromStr for MisrAlRaqmAlQawmi {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Error> {
        Self::parse(value)
    }
}

/// Converts with [`MisrAlRaqmAlQawmi::parse`], so `MisrAlRaqmAlQawmi::try_from("...")` validates.
impl TryFrom<&str> for MisrAlRaqmAlQawmi {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self, Error> {
        Self::parse(value)
    }
}

/// Writes the [`compact`] form, without separators.
impl fmt::Display for MisrAlRaqmAlQawmi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Borrows the [`compact`] form.
impl AsRef<str> for MisrAlRaqmAlQawmi {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched.
///
/// [`validate`] calls this first, and [`MisrAlRaqmAlQawmi`] stores its result. It never fails and never
/// panics: validation, not normalization, decides whether the value is acceptable. Applying it
/// twice gives the same result as applying it once.
///
/// # Examples
///
/// ```
/// assert_eq!(misr_al_raqm_al_qawmi::compact("29001011234567"), "29001011234567");
/// ```
#[must_use]
pub fn compact(value: &str) -> String {
    strip_separators(value)
}

// ---------------------------------------------------------------------------------------------
// The validator. It receives the compact form and applies the scheme's rules in order,
// returning the first rule broken. Every slice it takes is preceded by a character or
// length check, so slicing never splits a multi-byte character and never panics.

fn validate_compact(s: &str) -> Result<(), E> {
    // Governorate codes used in the national ID: 01-04 are the urban governorates (Cairo,
    // Alexandria, Port Said, Suez), 11-19 Lower Egypt, 21-29 Upper Egypt, 31-35 the frontier
    // governorates, and 88 for people born abroad.
    const GOVERNORATES: [u32; 28] = [
        1, 2, 3, 4, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 25, 26, 27, 28, 29, 31, 32,
        33, 34, 35, 88,
    ];
    // Digits only (else Characters), fourteen of them (else Length).
    check_digits(s, &[14])?;
    // Position 0 is the century of birth: 2 for 1900-1999, 3 for 2000-2099. Other values are
    // not issued, so they are a Structure error.
    let century = match s.as_bytes()[0] {
        b'2' => 1900,
        b'3' => 2000,
        _ => return Err(E::Structure),
    };
    // Positions 1-6 are YYMMDD; combined with the century they must be a real date.
    if !is_calendar_date(century + field(&s[1..3]), field(&s[3..5]), field(&s[5..7])) {
        return Err(E::Date);
    }
    // Positions 7-8 are the governorate of birth, which must be in the table. The serial
    // (9-12) is free and the final digit is not checked because its algorithm is unpublished.
    if GOVERNORATES.contains(&field(&s[7..9])) {
        Ok(())
    } else {
        Err(E::Structure)
    }
}

// ---------------------------------------------------------------------------------------------
// Private helpers. Each identifier crate carries its own copy of the helpers it uses, so the
// crates share no code and have no dependencies.

/// The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched.
fn strip_separators(value: &str) -> String {
    value
        .chars()
        .filter(|c| !matches!(c, ' ' | '.' | '-' | '/'))
        .collect()
}

/// True when `s` is non-empty and every character is an ASCII digit.
fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Every character a digit (else `Characters`), and one of the allowed lengths (else `Length`).
fn check_digits(s: &str, lengths: &[usize]) -> Result<(), Error> {
    if !is_digits(s) {
        return Err(Error::Characters);
    }
    if !lengths.contains(&s.len()) {
        return Err(Error::Length);
    }
    Ok(())
}

/// The decimal value of an all-digit string; long input saturates.
fn number(s: &str) -> u64 {
    s.bytes().fold(0u64, |n, b| {
        n.saturating_mul(10)
            .saturating_add(u64::from(b.wrapping_sub(b'0')))
    })
}

/// The decimal value of a short all-digit field (a day, a month, a year).
fn field(s: &str) -> u32 {
    u32::try_from(number(s)).unwrap_or(u32::MAX)
}

/// True when year, month (1 to 12) and day name a real calendar day; the year is a full year.
fn is_calendar_date(year: u32, month: u32, day: u32) -> bool {
    let leap = (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
    let last = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=last).contains(&day)
}

/// The README's code examples, compiled and run as doctests so that the README cannot drift
/// from the code.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;

#[cfg(test)]
mod tests {
    use super::*;

    /// The documented example is valid, and every constructor agrees with `validate`.
    #[test]
    fn example_is_valid() {
        assert_eq!(validate("29001011234567"), Ok(()));
        assert!(is_valid("29001011234567"));
        let id = MisrAlRaqmAlQawmi::parse("29001011234567").unwrap();
        assert_eq!(id.as_str(), compact("29001011234567"));
        assert_eq!(id.as_str(), "29001011234567");
        assert_eq!(id.to_string(), id.as_ref());
        assert_eq!(
            MisrAlRaqmAlQawmi::try_from("29001011234567"),
            Ok(id.clone())
        );
        assert_eq!(
            "29001011234567".parse::<MisrAlRaqmAlQawmi>(),
            Ok(id.clone())
        );
        assert_eq!(id.into_string(), compact("29001011234567"));
    }

    /// Every worked example in the spec gives the documented result.
    #[test]
    fn worked_examples() {
        assert_eq!(validate("29001011234567"), Ok(()));
        assert_eq!(validate("19001011234567"), Err(E::Structure));
        assert_eq!(validate("29002301234567"), Err(E::Date));
        assert_eq!(validate("29001019934567"), Err(E::Structure));
        assert_eq!(validate("2900101123456"), Err(E::Length));
        assert_eq!(validate("§9001011234567"), Err(E::Characters));
    }

    /// Invariant: `compact` is idempotent, and validating a value or its compact form agrees.
    #[test]
    fn compact_is_idempotent() {
        for (value, _) in WORKED {
            let once = compact(value);
            assert_eq!(compact(&once), once);
            assert_eq!(validate(value), validate(&once));
        }
    }

    /// Invariant: validation is total. No input panics, including multi-byte characters at
    /// every position and strings of every length up to well past the identifier's.
    #[test]
    fn never_panics() {
        let example: Vec<char> = "29001011234567".chars().collect();
        for i in 0..example.len() {
            for replacement in ['é', '€', '𝟘', '\u{0}', 'a', 'Z', '-', ' '] {
                let mut chars = example.clone();
                chars[i] = replacement;
                let value: String = chars.iter().collect();
                let _ = validate(&value);
                let _ = compact(&value);
            }
        }
        // A two-byte character in place of two one-byte characters keeps the byte length the
        // same, which catches a validator that checks the length in bytes and then slices.
        for i in 0..example.len().saturating_sub(1) {
            for replacement in ['é', 'ß', 'Ñ'] {
                let mut chars = example.clone();
                chars[i] = replacement;
                chars.remove(i + 1);
                let _ = validate(&chars.iter().collect::<String>());
            }
        }
        for n in 0..40 {
            for c in ['0', '9', 'A', 'é', '€', '§'] {
                let _ = validate(&c.to_string().repeat(n));
            }
        }
    }

    /// Invariant: an `Error` displays as a fixed description and never echoes the input.
    #[test]
    fn errors_do_not_echo_input() {
        let error = validate("§9001011234567").unwrap_err();
        assert_eq!(error, E::Characters);
        assert!(!error.to_string().contains('§'));
        assert_eq!(
            E::Checksum.to_string(),
            "the check digit or check letter does not match"
        );
    }

    /// The worked examples, shared by the tests above.
    const WORKED: &[(&str, Result<(), Error>)] = &[
        ("29001011234567", Ok(())),
        ("19001011234567", Err(Error::Structure)),
        ("29002301234567", Err(Error::Date)),
        ("29001019934567", Err(Error::Structure)),
        ("2900101123456", Err(Error::Length)),
        ("§9001011234567", Err(Error::Characters)),
    ];

    /// The `WORKED` table and the assertions in `worked_examples` agree.
    #[test]
    fn worked_table() {
        for (value, expected) in WORKED {
            assert_eq!(validate(value), *expected, "{value}");
        }
    }

    #[test]
    fn checks_century_date_and_governorate() {
        // Century digit 1 is not issued.
        assert_eq!(validate("19001011234567"), Err(E::Structure));
        // 30 February 1990 is not a real date.
        assert_eq!(validate("29002301234567"), Err(E::Date));
        // Governorate 99 does not exist.
        assert_eq!(validate("29001019934567"), Err(E::Structure));
    }

    #[test]
    fn covers_worked_cases() {
        assert_eq!(validate("2900101123456"), Err(E::Length));
    }
}
