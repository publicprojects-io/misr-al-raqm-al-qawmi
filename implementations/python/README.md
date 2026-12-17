# misr-al-raqm-al-qawmi-with-python

Validate the **National Number** of **Egypt** — الرقم القومي (Al-Raqm Al-Qawmi) (مصر (Miṣr)) — in Python.

- No runtime dependencies.
- One function to check a value, one type to carry a checked value.
- Every error names the rule that failed.
- Rules and worked examples are written down in a [specification](spec/index.md).
- The Python twin of the Rust crate [`misr-al-raqm-al-qawmi`](https://github.com/publicprojects-io/misr-al-raqm-al-qawmi/tree/main/implementations/rust): same rules, same results.

## Introduction

Fourteen digits. The first digit encodes century of birth (2 for 1900-1999, 3 for 2000-2099); the next six encode date of birth (YYMMDD); the next two encode governorate of birth/registration; the next four are a serial number whose own parity encodes sex (odd male, even female); the fourteenth digit is a check digit.

**Where to find it:** Printed on the Egyptian National Identity Card (بطاقة الرقم القومي) issued by Egypt's Civil Status Organization, and required for both public and private health-insurance and healthcare-facility registration.

| | |
|---|---|
| Country | Egypt (مصر (Miṣr)), ISO 3166 code `EG` |
| Identifier | National Number |
| Native name | الرقم القومي (Al-Raqm Al-Qawmi) |
| Check digit | none published; format rules only |

People mistype identifiers. A check digit, where the scheme has one, catches most single-digit
mistakes and swapped neighbours; format and date rules catch much of the rest. Validating at
the point of entry turns a silent data-quality problem into an immediate, specific message.

Validation is not verification. A valid value is well formed; only the issuing authority can say
whether it was issued, and to whom.

## Installation

```sh
pip install publicprojects-misr-al-raqm-al-qawmi
```

The package needs Python 3.10 or later and has no dependencies. Import it as `publicprojects_misr_al_raqm_al_qawmi`; it ships type information (`py.typed`), so mypy and other type checkers see its full API.

## Quick start

```python
from publicprojects_misr_al_raqm_al_qawmi import ErrorKind, is_valid, validate

# A well-formed value passes.
validate("29001011234567")  # None
is_valid("29001011234567")  # True

# A malformed value fails with the rule it broke.
validate("§9001011234567") is ErrorKind.CHARACTERS  # True
```

## Tutorial

### 1. Validate what the user typed

```python
from publicprojects_misr_al_raqm_al_qawmi import is_valid, validate

typed = "29001011234567"
if validate(typed) is None:
    # Accept the value.
    pass
assert is_valid(typed)
```

### 2. Tell the user what is wrong

```python
from publicprojects_misr_al_raqm_al_qawmi import ErrorKind, validate

messages = {
    ErrorKind.CHARACTERS: "This number contains characters that are not allowed.",
    ErrorKind.LENGTH: "This number has the wrong number of characters.",
    ErrorKind.CHECKSUM: "This number looks mistyped: its check digit does not match.",
    ErrorKind.DATE: "The date of birth in this number is not a real date.",
    ErrorKind.STRUCTURE: "This number does not follow the issuing rules.",
}

error = validate("§9001011234567")
assert error is not None
assert messages[error] == "This number contains characters that are not allowed."
```

### 3. Keep the validated value

```python
from publicprojects_misr_al_raqm_al_qawmi import MisrAlRaqmAlQawmi

number = MisrAlRaqmAlQawmi.parse("29001011234567")
assert number.value == "29001011234567"
assert str(number) == "29001011234567"
assert f"stored {len(number.value)} characters" == "stored 14 characters"
```

### 4. Normalize before storing

```python
from publicprojects_misr_al_raqm_al_qawmi import compact

assert compact("29001011234567") == "29001011234567"
```

### 5. Check many values at once

```python
from publicprojects_misr_al_raqm_al_qawmi import is_valid, validate

inputs = ["29001011234567", "§9001011234567", ""]
accepted = [value for value in inputs if is_valid(value)]
assert accepted == ["29001011234567"]

problems = sum(1 for value in inputs if validate(value) is not None)
assert problems == 2
```

### 6. Catch an invalid value

```python
from publicprojects_misr_al_raqm_al_qawmi import ErrorKind, IdentifierError, MisrAlRaqmAlQawmi

try:
    MisrAlRaqmAlQawmi.parse("§9001011234567")
except IdentifierError as error:
    assert error.kind is ErrorKind.CHARACTERS
    assert str(error) == ErrorKind.CHARACTERS.description
else:
    raise AssertionError("expected IdentifierError")

assert MisrAlRaqmAlQawmi.try_parse("§9001011234567") is None
```

## Examples

Every row below is a test in this package.

| Input | Result |
|---|---|
| `29001011234567` | `None` |
| `19001011234567` | `ErrorKind.STRUCTURE` |
| `29002301234567` | `ErrorKind.DATE` |
| `29001019934567` | `ErrorKind.STRUCTURE` |
| `2900101123456` | `ErrorKind.LENGTH` |
| `§9001011234567` | `ErrorKind.CHARACTERS` |

## Format

Fourteen digits. The first digit encodes century of birth (2 for 1900-1999, 3 for 2000-2099); the next six encode date of birth (YYMMDD); the next two encode governorate of birth/registration; the next four are a serial number whose own parity encodes sex (odd male, even female); the fourteenth digit is a check digit.

## Validation rules

Fourteen digits: a century digit (2 for the 1900s, 3 for the 2000s), YYMMDD, a two-digit governorate code, a four-digit serial and a final digit. The check-digit algorithm is not published, so the century, the date and the governorate are checked.

The rules run in order, and the first one broken is reported:

| Kind | Meaning for this identifier | Example input |
|---|---|---|
| `ErrorKind.CHARACTERS` | a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol | `§9001011234567` |
| `ErrorKind.LENGTH` | too few or too many characters once separators are removed | `2900101123456` |
| `ErrorKind.STRUCTURE` | a rule of the scheme is broken, such as an unassigned prefix, a reserved block, a region code that does not exist, or a serial that is never issued | `19001011234567` |
| `ErrorKind.DATE` | the embedded date of birth is not a real calendar date | `29002301234567` |

Nothing is repaired: a value is never trimmed, padded, re-cased or guessed. A value that breaks a
rule is reported, so the person who typed it can correct it.

## API

| Item | Purpose |
|---|---|
| `validate(value: str) -> ErrorKind | None` | Check a value; on failure, name the rule it broke. |
| `is_valid(value: str) -> bool` | Check a value when only yes or no matters. |
| `compact(value: str) -> str` | The normalized form that is validated and stored. |
| `MisrAlRaqmAlQawmi` | A validated, immutable value: `MisrAlRaqmAlQawmi(value)` or `MisrAlRaqmAlQawmi.parse(value)` (raise `IdentifierError`), `MisrAlRaqmAlQawmi.try_parse(value)` (returns `None`), `.value`, `str()`; equality, hashing and ordering use the compact form. |
| `ErrorKind` | Enum `CHARACTERS`, `LENGTH`, `CHECKSUM`, `DATE`, `STRUCTURE`; `.description` gives a fixed description. |
| `IdentifierError` | Raised by `parse`; `.kind` names the rule. Subclass of `ValueError`. |

A value that is not a `str` is a programming error, not invalid data: every function raises `TypeError` for it. Full documentation is in the docstrings (`help(publicprojects_misr_al_raqm_al_qawmi)`).

## Design

- **Specification first.** [spec/index.md](spec/index.md) is the contract. A change to a rule
  changes the spec, the code, the docstrings and the tests together.
- **Report, never repair.** Invalid input is reported, not corrected.
- **Total.** Validation returns for every string, including empty strings and any Unicode. A
  test feeds it multi-byte characters at every position.
- **Standalone.** No runtime dependencies, and no code shared with the other identifier
  packages in its family: it carries its own copy of every helper it uses.
- **Strict.** Fully typed (`mypy --strict`), `ruff` clean; ASCII-only character tests (never `str.isdigit`, which accepts other scripts), as the Rust crate's byte tests.
- **Same as Rust.** Results match the Rust crate `misr-al-raqm-al-qawmi` for every input.

## Privacy and security

A national identifier is personal data, and in many countries a sensitive one. Validate it where
it is entered; store it only where it is needed; keep it out of logs, URLs, analytics and error
messages. This package never logs, stores or transmits anything, and its errors carry no part
of the input.

## Limitations

- A valid value is well formed, not necessarily issued, current or belonging to the person who
  presents it. Only the issuing authority can confirm that.
- Only published rules are applied. This scheme publishes no check-digit algorithm, so format rules are all that can be checked.
- Rules follow the scheme as documented in the references below; issuing practice can change.

## Development

```sh
pytest                  # unit tests, worked examples and the README examples
mypy                    # strict type check of src and tests
ruff check && ruff format --check
```

## References

- [Egyptian National Identity Card](https://en.wikipedia.org/wiki/Egyptian_National_Identity_Card)
- [Specification](spec/index.md)
- Lily Design System `misr-al-raqm-al-qawmi-input` and `misr-al-raqm-al-qawmi-view` components, whose documented format
  and validator this package follows.

## License

MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, CC-BY-SA-4.0; see [LICENSE.md](LICENSE.md).
