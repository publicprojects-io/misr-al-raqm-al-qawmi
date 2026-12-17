# Spec: National Number (Egypt) — C#

- **Package**: `PublicProjects.MisrAlRaqmAlQawmi`
- **Source**: [`src/PublicProjects.MisrAlRaqmAlQawmi/MisrAlRaqmAlQawmi.cs`](../src/PublicProjects.MisrAlRaqmAlQawmi/MisrAlRaqmAlQawmi.cs)
- **Status**: implemented
- **Twin**: the Rust crate `misr-al-raqm-al-qawmi`, whose spec has the same rules and worked examples
- **Rules source**: Lily Design System `misr-al-raqm-al-qawmi` components and validator; [Egyptian National Identity Card](https://en.wikipedia.org/wiki/Egyptian_National_Identity_Card)

This file is the contract for the package and the source of truth. Where the code, the
XML documentation, the README or the tests disagree with it, this file wins: fix the other file, or
change this spec on purpose and bring the others, and the Rust twin, into line in the same change.

## Identifier

| | |
|---|---|
| Country | Egypt (مصر (Miṣr)) |
| ISO 3166 code | `EG` |
| Identifier | National Number |
| Native name | الرقم القومي (Al-Raqm Al-Qawmi) |
| Check digit | none published |

Fourteen digits. The first digit encodes century of birth (2 for 1900-1999, 3 for 2000-2099); the next six encode date of birth (YYMMDD); the next two encode governorate of birth/registration; the next four are a serial number whose own parity encodes sex (odd male, even female); the fourteenth digit is a check digit.

Where a person finds it: Printed on the Egyptian National Identity Card (بطاقة الرقم القومي) issued by Egypt's Civil Status Organization, and required for both public and private health-insurance and healthcare-facility registration.

## Format

Fourteen digits. The first digit encodes century of birth (2 for 1900-1999, 3 for 2000-2099); the next six encode date of birth (YYMMDD); the next two encode governorate of birth/registration; the next four are a serial number whose own parity encodes sex (odd male, even female); the fourteenth digit is a check digit.

## Normalization

### `MisrAlRaqmAlQawmi.Compact(string value) : string`

- The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched.
- Total over strings; throws `ArgumentNullException` only for null.
- Idempotent: `Compact(Compact(x)) == Compact(x)`.

| Input | `compact` |
|---|---|
| `29001011234567` | `29001011234567` |

## Contract

### `MisrAlRaqmAlQawmi.Validate(string value) : MisrAlRaqmAlQawmiError?`

- Validates the compact form; therefore validating `x` and validating `compact(x)` agree.
- Rules: Fourteen digits: a century digit (2 for the 1900s, 3 for the 2000s), YYMMDD, a two-digit governorate code, a four-digit serial and a final digit. The check-digit algorithm is not published, so the century, the date and the governorate are checked.
- The rules are tried in this order and the first broken is returned:

1. `MisrAlRaqmAlQawmiError.Characters`: a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol.
2. `MisrAlRaqmAlQawmiError.Length`: too few or too many characters once separators are removed.
3. `MisrAlRaqmAlQawmiError.Structure`: a rule of the scheme is broken, such as an unassigned prefix, a reserved block, a region code that does not exist, or a serial that is never issued.
4. `MisrAlRaqmAlQawmiError.Date`: the embedded date of birth is not a real calendar date.

- Nothing is repaired: no trimming to length, padding, re-casing or guessing.
- `null` means well formed, not issued.
- For every string, the result is the same as the Rust crate's `validate`
  (`Ok(())` ↔ `null`, `Err(Error::K)` ↔ `MisrAlRaqmAlQawmiError.K`).

- `MisrAlRaqmAlQawmi.IsValid(x)` is true exactly when `Validate(x)` is null; it is false for null.
- `MisrAlRaqmAlQawmi.Parse(x)` throws `MisrAlRaqmAlQawmiException` with `Error == e` exactly when `Validate(x) == e`; otherwise it holds `Compact(x)`.
- `MisrAlRaqmAlQawmi.TryParse(x, out id)` returns false exactly when `Parse` would throw.
- `Value` and `ToString()` give the compact form; equality and hashing compare it.
- The constructor is private; `default` holds an empty string and was never validated.

### Error kinds

| Kind | Description | Reachable in this package |
|---|---|---|
| `MisrAlRaqmAlQawmiError.Characters` | `characters that cannot appear in this identifier` | yes |
| `MisrAlRaqmAlQawmiError.Length` | `the wrong number of characters` | yes |
| `MisrAlRaqmAlQawmiError.Checksum` | `the check digit or check letter does not match` | no |
| `MisrAlRaqmAlQawmiError.Date` | `an embedded date that is not a real calendar date` | yes |
| `MisrAlRaqmAlQawmiError.Structure` | `a structural rule of the scheme is broken` | yes |

No error carries any part of the input.

## Worked examples

Each row is asserted by the package's tests, and by the Rust twin's.

| Input | Result |
|---|---|
| `29001011234567` | `null` |
| `19001011234567` | `MisrAlRaqmAlQawmiError.Structure` |
| `29002301234567` | `MisrAlRaqmAlQawmiError.Date` |
| `29001019934567` | `MisrAlRaqmAlQawmiError.Structure` |
| `2900101123456` | `MisrAlRaqmAlQawmiError.Length` |
| `§9001011234567` | `MisrAlRaqmAlQawmiError.Characters` |

## Invariants

- Pure: no I/O, no global state, no locale; the same input always gives the same result.
- Total: no string makes validation fail with anything other than an error kind, including empty
  strings, multi-byte characters at any position and strings of any length.
- No runtime dependencies, no code shared with other packages.
- Errors never echo the input.

## Out of scope

- Whether the identifier was issued, is current, or belongs to a particular person.
- Formatting an identifier for display with separators.
- Other identifiers issued by the same authority with a different shape.

## Change workflow

A change to a rule, a signature or an error condition updates, together and in the same change:

1. this file, and the Rust twin's spec;
2. the code in `src/PublicProjects.MisrAlRaqmAlQawmi/MisrAlRaqmAlQawmi.cs`, and the Rust twin's;
3. the XML documentation and the README;
4. the tests, including the worked examples table above.

## References

- [Egyptian National Identity Card](https://en.wikipedia.org/wiki/Egyptian_National_Identity_Card)
- Lily Design System `misr-al-raqm-al-qawmi-input` and `misr-al-raqm-al-qawmi-view` component documentation.
