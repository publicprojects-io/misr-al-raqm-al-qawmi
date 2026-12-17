# misr-al-raqm-al-qawmi-with-kotlin

Validate the **National Number** of **Egypt** — الرقم القومي (Al-Raqm Al-Qawmi) (مصر (Miṣr)) — in Kotlin.

- No runtime dependencies.
- One function to check a value, one type to carry a checked value.
- Every error names the rule that failed.
- Rules and worked examples are written down in a [specification](spec/index.md).
- The Kotlin twin of the Rust crate [`misr-al-raqm-al-qawmi`](https://github.com/publicprojects-io/misr-al-raqm-al-qawmi/tree/main/implementations/rust): same rules, same results.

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

Gradle (Kotlin DSL):

```kotlin
implementation("io.publicprojects:misr-al-raqm-al-qawmi-with-kotlin:0.1.1")
```

Maven:

```xml
<dependency>
  <groupId>io.publicprojects</groupId>
  <artifactId>misr-al-raqm-al-qawmi-with-kotlin</artifactId>
  <version>0.1.1</version>
</dependency>
```

The package targets the JVM, Java 17 or later, and its only runtime dependency is the Kotlin standard library. Its Kotlin package is `io.publicprojects.misr_al_raqm_al_qawmi`, so it can be used alongside the other identifier packages of this family. It is usable from Java too: the companion functions are `@JvmStatic`.

## Quick start

```kotlin
import io.publicprojects.misr_al_raqm_al_qawmi.MisrAlRaqmAlQawmi

// A well-formed value passes.
MisrAlRaqmAlQawmi.validate("29001011234567") // null
MisrAlRaqmAlQawmi.isValid("29001011234567") // true

// A malformed value fails with the rule it broke.
MisrAlRaqmAlQawmi.validate("\u00a79001011234567") // ErrorKind.CHARACTERS
```

## Tutorial

### 1. Validate what the user typed

```kotlin
import io.publicprojects.misr_al_raqm_al_qawmi.MisrAlRaqmAlQawmi
import io.publicprojects.misr_al_raqm_al_qawmi.ErrorKind
import io.publicprojects.misr_al_raqm_al_qawmi.IdentifierException
import kotlin.test.*

val typed = "29001011234567"
if (MisrAlRaqmAlQawmi.validate(typed) == null) {
    // Accept the value.
}
assertTrue(MisrAlRaqmAlQawmi.isValid(typed))
```

### 2. Tell the user what is wrong

```kotlin
import io.publicprojects.misr_al_raqm_al_qawmi.MisrAlRaqmAlQawmi
import io.publicprojects.misr_al_raqm_al_qawmi.ErrorKind
import io.publicprojects.misr_al_raqm_al_qawmi.IdentifierException
import kotlin.test.*

fun message(error: ErrorKind): String = when (error) {
    ErrorKind.CHARACTERS -> "This number contains characters that are not allowed."
    ErrorKind.LENGTH -> "This number has the wrong number of characters."
    ErrorKind.CHECKSUM -> "This number looks mistyped: its check digit does not match."
    ErrorKind.DATE -> "The date of birth in this number is not a real date."
    ErrorKind.STRUCTURE -> "This number does not follow the issuing rules."
}

val error = MisrAlRaqmAlQawmi.validate("\u00a79001011234567")
assertEquals("This number contains characters that are not allowed.", error?.let { message(it) })
```

### 3. Keep the validated value

```kotlin
import io.publicprojects.misr_al_raqm_al_qawmi.MisrAlRaqmAlQawmi
import io.publicprojects.misr_al_raqm_al_qawmi.ErrorKind
import io.publicprojects.misr_al_raqm_al_qawmi.IdentifierException
import kotlin.test.*

val id = MisrAlRaqmAlQawmi.parse("29001011234567")
assertEquals("29001011234567", id.value)
assertEquals("stored 14 characters", "stored ${id.value.length} characters")
```

### 4. Normalize before storing

```kotlin
import io.publicprojects.misr_al_raqm_al_qawmi.MisrAlRaqmAlQawmi
import io.publicprojects.misr_al_raqm_al_qawmi.ErrorKind
import io.publicprojects.misr_al_raqm_al_qawmi.IdentifierException
import kotlin.test.*

assertEquals("29001011234567", MisrAlRaqmAlQawmi.compact("29001011234567"))
```

### 5. Check many values at once

```kotlin
import io.publicprojects.misr_al_raqm_al_qawmi.MisrAlRaqmAlQawmi
import io.publicprojects.misr_al_raqm_al_qawmi.ErrorKind
import io.publicprojects.misr_al_raqm_al_qawmi.IdentifierException
import kotlin.test.*

val inputs = listOf("29001011234567", "\u00a79001011234567", "")
val accepted = inputs.filter { MisrAlRaqmAlQawmi.isValid(it) }
assertEquals(listOf("29001011234567"), accepted)

val problems = inputs.mapNotNull { MisrAlRaqmAlQawmi.validate(it) }
assertEquals(2, problems.size)
```

### 6. Catch an invalid value

```kotlin
import io.publicprojects.misr_al_raqm_al_qawmi.MisrAlRaqmAlQawmi
import io.publicprojects.misr_al_raqm_al_qawmi.ErrorKind
import io.publicprojects.misr_al_raqm_al_qawmi.IdentifierException
import kotlin.test.*

val thrown = assertFailsWith<IdentifierException> { MisrAlRaqmAlQawmi.parse("\u00a79001011234567") }
assertEquals(ErrorKind.CHARACTERS, thrown.kind)
assertNull(MisrAlRaqmAlQawmi.parseOrNull("\u00a79001011234567"))
```

## Examples

Every row below is a test in this package.

| Input | Result |
|---|---|
| `29001011234567` | `null` |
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
| `MisrAlRaqmAlQawmi.validate(value: String): ErrorKind?` | Check a value; on failure, name the rule it broke (`null` means valid). |
| `MisrAlRaqmAlQawmi.isValid(value: String): Boolean` | Check a value when only yes or no matters. |
| `MisrAlRaqmAlQawmi.compact(value: String): String` | The normalized form that is validated and stored. |
| `MisrAlRaqmAlQawmi` | A validated value: `parse` (throws), `parseOrNull`, `value`, `toString`, `equals`, `hashCode`, `compareTo`. |
| `ErrorKind` | `CHARACTERS`, `LENGTH`, `CHECKSUM`, `DATE`, `STRUCTURE`; `description` gives a fixed description. |
| `IdentifierException` | Thrown by `parse`; `kind` names the rule. Extends `IllegalArgumentException`. |

Parameters are non-null `String`s; a Java caller passing null gets a `NullPointerException`, a programming error rather than invalid data. Full documentation is in the KDoc.

## Design

- **Specification first.** [spec/index.md](spec/index.md) is the contract. A change to a rule
  changes the spec, the code, the KDoc and the tests together.
- **Report, never repair.** Invalid input is reported, not corrected.
- **Total.** Validation returns for every string, including empty strings and any Unicode. A
  test feeds it multi-byte characters at every position.
- **Standalone.** No runtime dependencies, and no code shared with the other identifier
  packages in its family: it carries its own copy of every helper it uses.
- **Strict.** Compiled with all warnings as errors; `MisrAlRaqmAlQawmi` is a final, immutable class (a plain class rather than a value class, so that Java callers see ordinary, unmangled method names).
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
mvn verify        # compile with all warnings (and -Wextra checks) as errors, then run the tests
```

## References

- [Egyptian National Identity Card](https://en.wikipedia.org/wiki/Egyptian_National_Identity_Card)
- [Specification](spec/index.md)
- Lily Design System `misr-al-raqm-al-qawmi-input` and `misr-al-raqm-al-qawmi-view` components, whose documented format
  and validator this package follows.

## License

MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, CC-BY-SA-4.0; see [LICENSE.md](LICENSE.md).
