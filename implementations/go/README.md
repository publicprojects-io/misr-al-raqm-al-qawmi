# misr-al-raqm-al-qawmi-with-go

Validate the **National Number** of **Egypt** — الرقم القومي (Al-Raqm Al-Qawmi) (مصر (Miṣr)) — in Go.

- No runtime dependencies.
- One function to check a value, one type to carry a checked value.
- Every error names the rule that failed.
- Rules and worked examples are written down in a [specification](spec/index.md).
- The Go twin of the Rust crate [`misr-al-raqm-al-qawmi`](https://github.com/publicprojects-io/misr-al-raqm-al-qawmi/tree/main/implementations/rust): same rules, same results.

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
go get github.com/publicprojects-io/misr-al-raqm-al-qawmi/implementations/go
```

The module needs Go 1.22 or later. Import it as `misr_al_raqm_al_qawmi "github.com/publicprojects-io/misr-al-raqm-al-qawmi/implementations/go"`.

## Quick start

```go
// A well-formed value passes.
misr_al_raqm_al_qawmi.Validate("29001011234567") // nil
misr_al_raqm_al_qawmi.IsValid("29001011234567") // true

// A malformed value fails with the rule it broke.
errors.Is(misr_al_raqm_al_qawmi.Validate("§9001011234567"), misr_al_raqm_al_qawmi.Characters) // true
```

## Tutorial

### 1. Validate what the user typed

```go
package main

import (
	"fmt"

	misr_al_raqm_al_qawmi "github.com/publicprojects-io/misr-al-raqm-al-qawmi/implementations/go"
)

func main() {
	typed := "29001011234567"
	if err := misr_al_raqm_al_qawmi.Validate(typed); err == nil {
		// Accept the value.
		fmt.Println("accepted")
	}
	// Output:
	// accepted
}
```

### 2. Tell the user what is wrong

```go
package main

import (
	"errors"
	"fmt"

	misr_al_raqm_al_qawmi "github.com/publicprojects-io/misr-al-raqm-al-qawmi/implementations/go"
)

func main() {
	message := func(err error) string {
		switch {
		case errors.Is(err, misr_al_raqm_al_qawmi.Characters):
			return "This number contains characters that are not allowed."
		case errors.Is(err, misr_al_raqm_al_qawmi.Length):
			return "This number has the wrong number of characters."
		case errors.Is(err, misr_al_raqm_al_qawmi.Checksum):
			return "This number looks mistyped: its check digit does not match."
		case errors.Is(err, misr_al_raqm_al_qawmi.Date):
			return "The date of birth in this number is not a real date."
		case errors.Is(err, misr_al_raqm_al_qawmi.Structure):
			return "This number does not follow the issuing rules."
		}
		return "This number is not valid."
	}

	fmt.Println(message(misr_al_raqm_al_qawmi.Validate("§9001011234567")))
	// Output:
	// This number contains characters that are not allowed.
}
```

### 3. Keep the validated value

```go
package main

import (
	"fmt"

	misr_al_raqm_al_qawmi "github.com/publicprojects-io/misr-al-raqm-al-qawmi/implementations/go"
)

func main() {
	id, err := misr_al_raqm_al_qawmi.Parse("29001011234567")
	if err != nil {
		panic(err)
	}
	fmt.Println(id)
	fmt.Printf("stored %d characters\n", len(id.String()))
	// Output:
	// 29001011234567
	// stored 14 characters
}
```

### 4. Normalize before storing

```go
package main

import (
	"fmt"

	misr_al_raqm_al_qawmi "github.com/publicprojects-io/misr-al-raqm-al-qawmi/implementations/go"
)

func main() {
	fmt.Println(misr_al_raqm_al_qawmi.Compact("29001011234567"))
	// Output:
	// 29001011234567
}
```

### 5. Check many values at once

```go
package main

import (
	"fmt"

	misr_al_raqm_al_qawmi "github.com/publicprojects-io/misr-al-raqm-al-qawmi/implementations/go"
)

func main() {
	inputs := []string{"29001011234567", "§9001011234567", ""}
	var accepted []string
	problems := 0
	for _, value := range inputs {
		if misr_al_raqm_al_qawmi.IsValid(value) {
			accepted = append(accepted, value)
		} else {
			problems++
		}
	}
	fmt.Println(len(accepted), problems)
	// Output:
	// 1 2
}
```

### 6. Catch an invalid value

```go
package main

import (
	"errors"
	"fmt"

	misr_al_raqm_al_qawmi "github.com/publicprojects-io/misr-al-raqm-al-qawmi/implementations/go"
)

func main() {
	_, err := misr_al_raqm_al_qawmi.Parse("§9001011234567")
	var kind misr_al_raqm_al_qawmi.ErrorKind
	fmt.Println(errors.As(err, &kind), kind == misr_al_raqm_al_qawmi.Characters)
	fmt.Println(err)
	// Output:
	// true true
	// characters that cannot appear in this identifier
}
```

## Examples

Every row below is a test in this package.

| Input | Result |
|---|---|
| `29001011234567` | `nil` |
| `19001011234567` | `misr_al_raqm_al_qawmi.Structure` |
| `29002301234567` | `misr_al_raqm_al_qawmi.Date` |
| `29001019934567` | `misr_al_raqm_al_qawmi.Structure` |
| `2900101123456` | `misr_al_raqm_al_qawmi.Length` |
| `§9001011234567` | `misr_al_raqm_al_qawmi.Characters` |

## Format

Fourteen digits. The first digit encodes century of birth (2 for 1900-1999, 3 for 2000-2099); the next six encode date of birth (YYMMDD); the next two encode governorate of birth/registration; the next four are a serial number whose own parity encodes sex (odd male, even female); the fourteenth digit is a check digit.

## Validation rules

Fourteen digits: a century digit (2 for the 1900s, 3 for the 2000s), YYMMDD, a two-digit governorate code, a four-digit serial and a final digit. The check-digit algorithm is not published, so the century, the date and the governorate are checked.

The rules run in order, and the first one broken is reported:

| Kind | Meaning for this identifier | Example input |
|---|---|---|
| `Characters` | a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol | `§9001011234567` |
| `Length` | too few or too many characters once separators are removed | `2900101123456` |
| `Structure` | a rule of the scheme is broken, such as an unassigned prefix, a reserved block, a region code that does not exist, or a serial that is never issued | `19001011234567` |
| `Date` | the embedded date of birth is not a real calendar date | `29002301234567` |

Nothing is repaired: a value is never trimmed, padded, re-cased or guessed. A value that breaks a
rule is reported, so the person who typed it can correct it.

## API

| Item | Purpose |
|---|---|
| `Validate(value string) error` | Check a value; on failure, return the `ErrorKind` of the rule it broke. |
| `IsValid(value string) bool` | Check a value when only yes or no matters. |
| `Compact(value string) string` | The normalized form that is validated and stored. |
| `MisrAlRaqmAlQawmi` | A validated value: `Parse` (returns an error), `String`, `MarshalText`, `UnmarshalText`; comparable with `==`. |
| `ErrorKind` | `Characters`, `Length`, `Checksum`, `Date`, `Structure`; implements `error`, so `errors.Is` and `errors.As` work. |

Every exported function is total over strings: none panics. Full documentation is in the Go doc comments (`go doc`).

## Design

- **Specification first.** [spec/index.md](spec/index.md) is the contract. A change to a rule
  changes the spec, the code, the Go doc comments and the tests together.
- **Report, never repair.** Invalid input is reported, not corrected.
- **Total.** Validation returns for every string, including empty strings and any Unicode. A
  test feeds it multi-byte characters at every position.
- **Standalone.** No runtime dependencies, and no code shared with the other identifier
  packages in its family: it carries its own copy of every helper it uses.
- **Strict.** `go vet` clean; byte-level ASCII tests, as the Rust crate's.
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
go test ./...   # unit tests, worked examples and the README examples
go vet ./...
```

## References

- [Egyptian National Identity Card](https://en.wikipedia.org/wiki/Egyptian_National_Identity_Card)
- [Specification](spec/index.md)
- Lily Design System `misr-al-raqm-al-qawmi-input` and `misr-al-raqm-al-qawmi-view` components, whose documented format
  and validator this package follows.

## License

MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, CC-BY-SA-4.0; see [LICENSE.md](LICENSE.md).
