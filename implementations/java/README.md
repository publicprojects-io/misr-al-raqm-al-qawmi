# misr-al-raqm-al-qawmi-with-java

Validate the **National Number** of **Egypt** — الرقم القومي (Al-Raqm Al-Qawmi) (مصر (Miṣr)) — in Java.

- No runtime dependencies.
- One function to check a value, one type to carry a checked value.
- Every error names the rule that failed.
- Rules and worked examples are written down in a [specification](spec/index.md).
- The Java twin of the Rust crate [`misr-al-raqm-al-qawmi`](https://github.com/publicprojects-io/misr-al-raqm-al-qawmi/tree/main/implementations/rust): same rules, same results.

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

Maven:

```xml
<dependency>
  <groupId>io.publicprojects</groupId>
  <artifactId>misr-al-raqm-al-qawmi-with-java</artifactId>
  <version>0.1.1</version>
</dependency>
```

Gradle:

```kotlin
implementation("io.publicprojects:misr-al-raqm-al-qawmi-with-java:0.1.1")
```

The package needs Java 17 or later. Its Java package is `io.publicprojects.misr_al_raqm_al_qawmi` (the JPMS module has the same name), so it can be used alongside the other identifier packages of this family.

## Quick start

```java
import io.publicprojects.misr_al_raqm_al_qawmi.MisrAlRaqmAlQawmi;

// A well-formed value passes.
MisrAlRaqmAlQawmi.validate("29001011234567"); // Optional.empty
MisrAlRaqmAlQawmi.isValid("29001011234567"); // true

// A malformed value fails with the rule it broke.
MisrAlRaqmAlQawmi.validate("\u00a79001011234567"); // Optional[CHARACTERS]
```

## Tutorial

### 1. Validate what the user typed

```java
import io.publicprojects.misr_al_raqm_al_qawmi.MisrAlRaqmAlQawmi;
import io.publicprojects.misr_al_raqm_al_qawmi.ErrorKind;
import io.publicprojects.misr_al_raqm_al_qawmi.IdentifierException;
import java.util.List;
import java.util.Optional;
import static org.junit.jupiter.api.Assertions.*;

String typed = "29001011234567";
if (MisrAlRaqmAlQawmi.validate(typed).isEmpty()) {
    // Accept the value.
}
assertTrue(MisrAlRaqmAlQawmi.isValid(typed));
```

### 2. Tell the user what is wrong

```java
import io.publicprojects.misr_al_raqm_al_qawmi.MisrAlRaqmAlQawmi;
import io.publicprojects.misr_al_raqm_al_qawmi.ErrorKind;
import io.publicprojects.misr_al_raqm_al_qawmi.IdentifierException;
import java.util.List;
import java.util.Optional;
import static org.junit.jupiter.api.Assertions.*;

java.util.function.Function<ErrorKind, String> message = error -> switch (error) {
        case CHARACTERS -> "This number contains characters that are not allowed.";
        case LENGTH -> "This number has the wrong number of characters.";
        case CHECKSUM -> "This number looks mistyped: its check digit does not match.";
        case DATE -> "The date of birth in this number is not a real date.";
        case STRUCTURE -> "This number does not follow the issuing rules.";
};

Optional<ErrorKind> error = MisrAlRaqmAlQawmi.validate("\u00a79001011234567");
assertEquals("This number contains characters that are not allowed.", error.map(message).orElse(""));
```

### 3. Keep the validated value

```java
import io.publicprojects.misr_al_raqm_al_qawmi.MisrAlRaqmAlQawmi;
import io.publicprojects.misr_al_raqm_al_qawmi.ErrorKind;
import io.publicprojects.misr_al_raqm_al_qawmi.IdentifierException;
import java.util.List;
import java.util.Optional;
import static org.junit.jupiter.api.Assertions.*;

MisrAlRaqmAlQawmi id = MisrAlRaqmAlQawmi.parse("29001011234567");
assertEquals("29001011234567", id.value());
assertEquals("stored 14 characters", "stored " + id.value().length() + " characters");
```

### 4. Normalize before storing

```java
import io.publicprojects.misr_al_raqm_al_qawmi.MisrAlRaqmAlQawmi;
import io.publicprojects.misr_al_raqm_al_qawmi.ErrorKind;
import io.publicprojects.misr_al_raqm_al_qawmi.IdentifierException;
import java.util.List;
import java.util.Optional;
import static org.junit.jupiter.api.Assertions.*;

assertEquals("29001011234567", MisrAlRaqmAlQawmi.compact("29001011234567"));
```

### 5. Check many values at once

```java
import io.publicprojects.misr_al_raqm_al_qawmi.MisrAlRaqmAlQawmi;
import io.publicprojects.misr_al_raqm_al_qawmi.ErrorKind;
import io.publicprojects.misr_al_raqm_al_qawmi.IdentifierException;
import java.util.List;
import java.util.Optional;
import static org.junit.jupiter.api.Assertions.*;

List<String> inputs = List.of("29001011234567", "\u00a79001011234567", "");
List<String> accepted = inputs.stream().filter(MisrAlRaqmAlQawmi::isValid).toList();
assertEquals(List.of("29001011234567"), accepted);

long problems = inputs.stream().map(MisrAlRaqmAlQawmi::validate).filter(Optional::isPresent).count();
assertEquals(2, problems);
```

### 6. Catch an invalid value

```java
import io.publicprojects.misr_al_raqm_al_qawmi.MisrAlRaqmAlQawmi;
import io.publicprojects.misr_al_raqm_al_qawmi.ErrorKind;
import io.publicprojects.misr_al_raqm_al_qawmi.IdentifierException;
import java.util.List;
import java.util.Optional;
import static org.junit.jupiter.api.Assertions.*;

IdentifierException thrown = assertThrows(IdentifierException.class, () -> MisrAlRaqmAlQawmi.parse("\u00a79001011234567"));
assertEquals(ErrorKind.CHARACTERS, thrown.kind());
assertTrue(MisrAlRaqmAlQawmi.tryParse("\u00a79001011234567").isEmpty());
```

## Examples

Every row below is a test in this package.

| Input | Result |
|---|---|
| `29001011234567` | `Optional.empty()` |
| `19001011234567` | `Optional.of(ErrorKind.STRUCTURE)` |
| `29002301234567` | `Optional.of(ErrorKind.DATE)` |
| `29001019934567` | `Optional.of(ErrorKind.STRUCTURE)` |
| `2900101123456` | `Optional.of(ErrorKind.LENGTH)` |
| `§9001011234567` | `Optional.of(ErrorKind.CHARACTERS)` |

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
| `MisrAlRaqmAlQawmi.validate(String) : Optional<ErrorKind>` | Check a value; on failure, name the rule it broke. |
| `MisrAlRaqmAlQawmi.isValid(String) : boolean` | Check a value when only yes or no matters. |
| `MisrAlRaqmAlQawmi.compact(String) : String` | The normalized form that is validated and stored. |
| `MisrAlRaqmAlQawmi` | A validated value: `parse` (throws), `tryParse` (returns `Optional`), `value`, `toString`, `equals`, `hashCode`, `compareTo`. |
| `ErrorKind` | `CHARACTERS`, `LENGTH`, `CHECKSUM`, `DATE`, `STRUCTURE`; `description()` gives a fixed description. |
| `IdentifierException` | Thrown by `parse`; `kind()` names the rule. Extends `IllegalArgumentException`. |

A null string is a programming error, not invalid data: every method throws `NullPointerException` for it. Full documentation is in the Javadoc.

## Design

- **Specification first.** [spec/index.md](spec/index.md) is the contract. A change to a rule
  changes the spec, the code, the Javadoc and the tests together.
- **Report, never repair.** Invalid input is reported, not corrected.
- **Total.** Validation returns for every string, including empty strings and any Unicode. A
  test feeds it multi-byte characters at every position.
- **Standalone.** No runtime dependencies, and no code shared with the other identifier
  packages in its family: it carries its own copy of every helper it uses.
- **Strict.** Compiled with `-Xlint:all -Werror`; the class is final and immutable.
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
mvn verify        # compile with all lint warnings as errors, then run the tests
mvn javadoc:javadoc
```

## References

- [Egyptian National Identity Card](https://en.wikipedia.org/wiki/Egyptian_National_Identity_Card)
- [Specification](spec/index.md)
- Lily Design System `misr-al-raqm-al-qawmi-input` and `misr-al-raqm-al-qawmi-view` components, whose documented format
  and validator this package follows.

## License

MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, CC-BY-SA-4.0; see [LICENSE.md](LICENSE.md).
