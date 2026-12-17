# Spec: National Number (Egypt) — C

- **Package**: `misr-al-raqm-al-qawmi-with-c`
- **Source**: [`src/misr_al_raqm_al_qawmi.c`](../src/misr_al_raqm_al_qawmi.c)
- **Status**: implemented
- **Twin**: the Rust crate `misr-al-raqm-al-qawmi`, whose spec has the same rules and worked examples
- **Rules source**: Lily Design System `misr-al-raqm-al-qawmi` components and validator; [Egyptian National Identity Card](https://en.wikipedia.org/wiki/Egyptian_National_Identity_Card)

This file is the contract for the package and the source of truth. Where the code, the
Doxygen comments, the README or the tests disagree with it, this file wins: fix the other file, or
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

### `size_t misr_al_raqm_al_qawmi_compact(const char *value, char *out, size_t out_size)`

- The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched.
- Total over strings; `NULL` compacts to the empty string; returns the full length and writes at most `out_size` bytes, NUL included.
- Idempotent: `compact(compact(x)) == compact(x)`.

| Input | `compact` |
|---|---|
| `29001011234567` | `29001011234567` |

## Contract

### `misr_al_raqm_al_qawmi_result misr_al_raqm_al_qawmi_validate(const char *value)`

- Validates the compact form; therefore validating `x` and validating `compact(x)` agree.
- Rules: Fourteen digits: a century digit (2 for the 1900s, 3 for the 2000s), YYMMDD, a two-digit governorate code, a four-digit serial and a final digit. The check-digit algorithm is not published, so the century, the date and the governorate are checked.
- The rules are tried in this order and the first broken is returned:

1. `MISR_AL_RAQM_AL_QAWMI_CHARACTERS`: a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol.
2. `MISR_AL_RAQM_AL_QAWMI_LENGTH`: too few or too many characters once separators are removed.
3. `MISR_AL_RAQM_AL_QAWMI_STRUCTURE`: a rule of the scheme is broken, such as an unassigned prefix, a reserved block, a region code that does not exist, or a serial that is never issued.
4. `MISR_AL_RAQM_AL_QAWMI_DATE`: the embedded date of birth is not a real calendar date.

- Nothing is repaired: no trimming to length, padding, re-casing or guessing.
- `MISR_AL_RAQM_AL_QAWMI_OK` means well formed, not issued.
- For every string, the result is the same as the Rust crate's `validate`
  (`Ok(())` ↔ `MISR_AL_RAQM_AL_QAWMI_OK`, `Err(Error::K)` ↔ `MISR_AL_RAQM_AL_QAWMI_K`).

- `misr_al_raqm_al_qawmi_validate` returns `MISR_AL_RAQM_AL_QAWMI_OK` (zero) or exactly one of the five error kinds; `NULL` gives `MISR_AL_RAQM_AL_QAWMI_CHARACTERS`.
- `misr_al_raqm_al_qawmi_is_valid(x)` is true exactly when `misr_al_raqm_al_qawmi_validate(x)` is `MISR_AL_RAQM_AL_QAWMI_OK`.
- `misr_al_raqm_al_qawmi_compact(x, out, size)` returns the length of the compact form and, when `out` is not `NULL` and `size` is not zero, writes as much of it as fits followed by a NUL (as `snprintf` does); `out` may be `NULL` (then nothing is written).
- `misr_al_raqm_al_qawmi_parse(x, &v)` returns what `misr_al_raqm_al_qawmi_validate(x)` returns; on `MISR_AL_RAQM_AL_QAWMI_OK`, `v.compact` holds the compact form, otherwise the empty string.
- `misr_al_raqm_al_qawmi_describe(k)` returns the fixed description of `k`, the same text as the Rust crate's `Display`.

### Error kinds

| Kind | Description | Reachable in this package |
|---|---|---|
| `MISR_AL_RAQM_AL_QAWMI_CHARACTERS` | `characters that cannot appear in this identifier` | yes |
| `MISR_AL_RAQM_AL_QAWMI_LENGTH` | `the wrong number of characters` | yes |
| `MISR_AL_RAQM_AL_QAWMI_CHECKSUM` | `the check digit or check letter does not match` | no |
| `MISR_AL_RAQM_AL_QAWMI_DATE` | `an embedded date that is not a real calendar date` | yes |
| `MISR_AL_RAQM_AL_QAWMI_STRUCTURE` | `a structural rule of the scheme is broken` | yes |

No error carries any part of the input.

## Worked examples

Each row is asserted by the package's tests, and by the Rust twin's.

| Input | Result |
|---|---|
| `29001011234567` | `MISR_AL_RAQM_AL_QAWMI_OK` |
| `19001011234567` | `MISR_AL_RAQM_AL_QAWMI_STRUCTURE` |
| `29002301234567` | `MISR_AL_RAQM_AL_QAWMI_DATE` |
| `29001019934567` | `MISR_AL_RAQM_AL_QAWMI_STRUCTURE` |
| `2900101123456` | `MISR_AL_RAQM_AL_QAWMI_LENGTH` |
| `§9001011234567` | `MISR_AL_RAQM_AL_QAWMI_CHARACTERS` |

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
2. the code in `src/misr_al_raqm_al_qawmi.c`, and the Rust twin's;
3. the Doxygen comments and the README;
4. the tests, including the worked examples table above.

## References

- [Egyptian National Identity Card](https://en.wikipedia.org/wiki/Egyptian_National_Identity_Card)
- Lily Design System `misr-al-raqm-al-qawmi-input` and `misr-al-raqm-al-qawmi-view` component documentation.
