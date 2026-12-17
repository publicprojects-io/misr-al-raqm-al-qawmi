# misr-al-raqm-al-qawmi-with-c

Validate the **National Number** of **Egypt** — الرقم القومي (Al-Raqm Al-Qawmi) (مصر (Miṣr)) — in C.

- No runtime dependencies.
- One function to check a value, one type to carry a checked value.
- Every error names the rule that failed.
- Rules and worked examples are written down in a [specification](spec/index.md).
- The C twin of the Rust crate [`misr-al-raqm-al-qawmi`](https://github.com/publicprojects-io/misr-al-raqm-al-qawmi/tree/main/implementations/rust): same rules, same results.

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

Copy `include/misr_al_raqm_al_qawmi.h` and `src/misr_al_raqm_al_qawmi.c` into your project, or build the static library:

```sh
make            # build/libmisr_al_raqm_al_qawmi.a
make test       # unit tests, worked examples, README examples, and a sanitizer run
```

or with CMake:

```sh
cmake -S . -B build/cmake && cmake --build build/cmake && ctest --test-dir build/cmake
```

The library needs a C11 compiler and nothing else: no allocation in the common case, no global state, no locale. Include it as `#include "misr_al_raqm_al_qawmi.h"`.

## Quick start

```c
#include "misr_al_raqm_al_qawmi.h"

/* A well-formed value passes. */
misr_al_raqm_al_qawmi_validate("29001011234567"); /* MISR_AL_RAQM_AL_QAWMI_OK */
misr_al_raqm_al_qawmi_is_valid("29001011234567"); /* true */

/* A malformed value fails with the rule it broke. */
misr_al_raqm_al_qawmi_validate("§9001011234567"); /* MISR_AL_RAQM_AL_QAWMI_CHARACTERS */
```

## Tutorial

### 1. Validate what the user typed

```c
#include <assert.h>
#include "misr_al_raqm_al_qawmi.h"

void example_validate(void) {
    const char *typed = "29001011234567";
    if (misr_al_raqm_al_qawmi_validate(typed) == MISR_AL_RAQM_AL_QAWMI_OK) {
        /* Accept the value. */
    }
    assert(misr_al_raqm_al_qawmi_is_valid(typed));
}
```

### 2. Tell the user what is wrong

```c
#include <assert.h>
#include <string.h>
#include "misr_al_raqm_al_qawmi.h"

static const char *message(misr_al_raqm_al_qawmi_result result) {
    switch (result) {
    case MISR_AL_RAQM_AL_QAWMI_OK:
        return "";
    case MISR_AL_RAQM_AL_QAWMI_CHARACTERS:
        return "This number contains characters that are not allowed.";
    case MISR_AL_RAQM_AL_QAWMI_LENGTH:
        return "This number has the wrong number of characters.";
    case MISR_AL_RAQM_AL_QAWMI_CHECKSUM:
        return "This number looks mistyped: its check digit does not match.";
    case MISR_AL_RAQM_AL_QAWMI_DATE:
        return "The date of birth in this number is not a real date.";
    case MISR_AL_RAQM_AL_QAWMI_STRUCTURE:
        return "This number does not follow the issuing rules.";
    }
    return "This number is not valid.";
}

void example_message(void) {
    assert(strcmp(message(misr_al_raqm_al_qawmi_validate("§9001011234567")), "This number contains characters that are not allowed.") == 0);
}
```

### 3. Keep the validated value

```c
#include <assert.h>
#include <string.h>
#include "misr_al_raqm_al_qawmi.h"

void example_parse(void) {
    misr_al_raqm_al_qawmi_value id;
    if (misr_al_raqm_al_qawmi_parse("29001011234567", &id) == MISR_AL_RAQM_AL_QAWMI_OK) {
        /* id.compact holds the compact form, ready to store. */
        assert(strcmp(id.compact, "29001011234567") == 0);
    }
}
```

### 4. Normalize before storing

```c
#include <assert.h>
#include <string.h>
#include "misr_al_raqm_al_qawmi.h"

void example_compact(void) {
    char out[64];
    /* Returns the length the compact form needs, like snprintf. */
    size_t needed = misr_al_raqm_al_qawmi_compact("29001011234567", out, sizeof out);
    assert(needed < sizeof out);
    assert(strcmp(out, "29001011234567") == 0);
}
```

### 5. Check many values at once

```c
#include <assert.h>
#include "misr_al_raqm_al_qawmi.h"

void example_many(void) {
    const char *inputs[] = {"29001011234567", "§9001011234567", ""};
    size_t accepted = 0;
    size_t problems = 0;
    for (size_t i = 0; i < sizeof inputs / sizeof inputs[0]; i++) {
        if (misr_al_raqm_al_qawmi_is_valid(inputs[i])) {
            accepted++;
        } else {
            problems++;
        }
    }
    assert(accepted == 1 && problems == 2);
}
```

### 6. Describe an invalid value

```c
#include <assert.h>
#include <string.h>
#include "misr_al_raqm_al_qawmi.h"

void example_describe(void) {
    misr_al_raqm_al_qawmi_result result = misr_al_raqm_al_qawmi_validate("§9001011234567");
    assert(result == MISR_AL_RAQM_AL_QAWMI_CHARACTERS);
    /* The description names the rule; it never contains any part of the input. */
    assert(strcmp(misr_al_raqm_al_qawmi_describe(result), "characters that cannot appear in this identifier") == 0);
}
```

## Examples

Every row below is a test in this package.

| Input | Result |
|---|---|
| `29001011234567` | `MISR_AL_RAQM_AL_QAWMI_OK` |
| `19001011234567` | `MISR_AL_RAQM_AL_QAWMI_STRUCTURE` |
| `29002301234567` | `MISR_AL_RAQM_AL_QAWMI_DATE` |
| `29001019934567` | `MISR_AL_RAQM_AL_QAWMI_STRUCTURE` |
| `2900101123456` | `MISR_AL_RAQM_AL_QAWMI_LENGTH` |
| `§9001011234567` | `MISR_AL_RAQM_AL_QAWMI_CHARACTERS` |

## Format

Fourteen digits. The first digit encodes century of birth (2 for 1900-1999, 3 for 2000-2099); the next six encode date of birth (YYMMDD); the next two encode governorate of birth/registration; the next four are a serial number whose own parity encodes sex (odd male, even female); the fourteenth digit is a check digit.

## Validation rules

Fourteen digits: a century digit (2 for the 1900s, 3 for the 2000s), YYMMDD, a two-digit governorate code, a four-digit serial and a final digit. The check-digit algorithm is not published, so the century, the date and the governorate are checked.

The rules run in order, and the first one broken is reported:

| Kind | Meaning for this identifier | Example input |
|---|---|---|
| `MISR_AL_RAQM_AL_QAWMI_CHARACTERS` | a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol | `§9001011234567` |
| `MISR_AL_RAQM_AL_QAWMI_LENGTH` | too few or too many characters once separators are removed | `2900101123456` |
| `MISR_AL_RAQM_AL_QAWMI_STRUCTURE` | a rule of the scheme is broken, such as an unassigned prefix, a reserved block, a region code that does not exist, or a serial that is never issued | `19001011234567` |
| `MISR_AL_RAQM_AL_QAWMI_DATE` | the embedded date of birth is not a real calendar date | `29002301234567` |

Nothing is repaired: a value is never trimmed, padded, re-cased or guessed. A value that breaks a
rule is reported, so the person who typed it can correct it.

## API

| Item | Purpose |
|---|---|
| `misr_al_raqm_al_qawmi_result misr_al_raqm_al_qawmi_validate(const char *value)` | Check a value: `MISR_AL_RAQM_AL_QAWMI_OK`, or the kind of the first rule it broke. |
| `bool misr_al_raqm_al_qawmi_is_valid(const char *value)` | Check a value when only yes or no matters. |
| `size_t misr_al_raqm_al_qawmi_compact(const char *value, char *out, size_t out_size)` | Write the normalized form that is validated and stored; returns the length it needs, like `snprintf`. |
| `misr_al_raqm_al_qawmi_validate_n`, `misr_al_raqm_al_qawmi_is_valid_n`, `misr_al_raqm_al_qawmi_compact_n` | The same, for a string given by pointer and length (which may hold NUL bytes). |
| `misr_al_raqm_al_qawmi_result misr_al_raqm_al_qawmi_parse(const char *value, misr_al_raqm_al_qawmi_value *out)` | Validate and keep the compact form in a `misr_al_raqm_al_qawmi_value`. |
| `const char *misr_al_raqm_al_qawmi_describe(misr_al_raqm_al_qawmi_result result)` | A short description of the rule, which never contains any part of the input. |
| `misr_al_raqm_al_qawmi_result` | `MISR_AL_RAQM_AL_QAWMI_OK` (0), `MISR_AL_RAQM_AL_QAWMI_CHARACTERS`, `MISR_AL_RAQM_AL_QAWMI_LENGTH`, `MISR_AL_RAQM_AL_QAWMI_CHECKSUM`, `MISR_AL_RAQM_AL_QAWMI_DATE`, `MISR_AL_RAQM_AL_QAWMI_STRUCTURE`. |

Every function is total over NUL-terminated strings, of any length and any bytes, and never reads or writes out of bounds. A `NULL` value is rejected as `MISR_AL_RAQM_AL_QAWMI_CHARACTERS` (and compacts to the empty string). Every public symbol starts with `misr_al_raqm_al_qawmi_` or `MISR_AL_RAQM_AL_QAWMI_`, so this library links together with the other libraries of its family. Full documentation is in the Doxygen comments of `include/misr_al_raqm_al_qawmi.h`.

## Design

- **Specification first.** [spec/index.md](spec/index.md) is the contract. A change to a rule
  changes the spec, the code, the Doxygen comments and the tests together.
- **Report, never repair.** Invalid input is reported, not corrected.
- **Total.** Validation returns for every string, including empty strings and any Unicode. A
  test feeds it multi-byte characters at every position.
- **Standalone.** No runtime dependencies, and no code shared with the other identifier
  packages in its family: it carries its own copy of every helper it uses.
- **Strict.** Built with `-std=c11 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion`, and tested under AddressSanitizer and UndefinedBehaviorSanitizer; byte-level ASCII tests, as the Rust crate's.
- **No allocation in the common case.** The compact form is built in a 256-byte stack buffer; only a compact form longer than that (far beyond any identifier) is built on the heap, so even a very long string gets exactly the Rust crate's answer.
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
make test    # unit tests, worked examples, README examples, sanitizer run
make clean
```

## References

- [Egyptian National Identity Card](https://en.wikipedia.org/wiki/Egyptian_National_Identity_Card)
- [Specification](spec/index.md)
- Lily Design System `misr-al-raqm-al-qawmi-input` and `misr-al-raqm-al-qawmi-view` components, whose documented format
  and validator this package follows.

## License

MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, CC-BY-SA-4.0; see [LICENSE.md](LICENSE.md).
