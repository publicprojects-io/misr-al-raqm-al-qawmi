# misr-al-raqm-al-qawmi-with-ruby

Validate the **National Number** of **Egypt** — الرقم القومي (Al-Raqm Al-Qawmi) (مصر (Miṣr)) — in Ruby.

- No runtime dependencies.
- One function to check a value, one type to carry a checked value.
- Every error names the rule that failed.
- Rules and worked examples are written down in a [specification](spec/index.md).
- The Ruby twin of the Rust crate [`misr-al-raqm-al-qawmi`](https://github.com/publicprojects-io/misr-al-raqm-al-qawmi/tree/main/implementations/rust): same rules, same results.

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
gem install publicprojects-misr-al-raqm-al-qawmi
```

Or in a Gemfile:

```ruby
gem "publicprojects-misr-al-raqm-al-qawmi"
```

The gem needs Ruby 3.0 or later and has no dependencies. Load it with `require "publicprojects/misr_al_raqm_al_qawmi"`; everything lives in the module `PublicProjects::MisrAlRaqmAlQawmi`, so gems of this family can be loaded together.

## Quick start

```ruby
require "publicprojects/misr_al_raqm_al_qawmi"

# A well-formed value passes.
PublicProjects::MisrAlRaqmAlQawmi.validate("29001011234567") # => nil
PublicProjects::MisrAlRaqmAlQawmi.valid?("29001011234567") # => true

# A malformed value fails with the rule it broke.
PublicProjects::MisrAlRaqmAlQawmi.validate("§9001011234567") # => :characters
```

## Tutorial

### 1. Validate what the user typed

```ruby
require "publicprojects/misr_al_raqm_al_qawmi"

typed = "29001011234567"
PublicProjects::MisrAlRaqmAlQawmi.validate(typed) # => nil
PublicProjects::MisrAlRaqmAlQawmi.valid?(typed) # => true
```

### 2. Tell the user what is wrong

```ruby
require "publicprojects/misr_al_raqm_al_qawmi"

messages = {
  characters: "This number contains characters that are not allowed.",
  length: "This number has the wrong number of characters.",
  checksum: "This number looks mistyped: its check digit does not match.",
  date: "The date of birth in this number is not a real date.",
  structure: "This number does not follow the issuing rules."
}

error = PublicProjects::MisrAlRaqmAlQawmi.validate("§9001011234567")
error # => :characters
messages.fetch(error) # => "This number contains characters that are not allowed."
```

### 3. Keep the validated value

```ruby
require "publicprojects/misr_al_raqm_al_qawmi"

number = PublicProjects::MisrAlRaqmAlQawmi::Identifier.parse("29001011234567")
number.value # => "29001011234567"
number.to_s # => "29001011234567"
"stored #{number.value.length} characters" # => "stored 14 characters"
```

### 4. Normalize before storing

```ruby
require "publicprojects/misr_al_raqm_al_qawmi"

PublicProjects::MisrAlRaqmAlQawmi.compact("29001011234567") # => "29001011234567"
```

### 5. Check many values at once

```ruby
require "publicprojects/misr_al_raqm_al_qawmi"

inputs = ["29001011234567", "§9001011234567", ""]
inputs.select { |value| PublicProjects::MisrAlRaqmAlQawmi.valid?(value) } # => ["29001011234567"]
inputs.count { |value| PublicProjects::MisrAlRaqmAlQawmi.validate(value) } # => 2
```

### 6. Catch an invalid value

```ruby
require "publicprojects/misr_al_raqm_al_qawmi"

error =
  begin
    PublicProjects::MisrAlRaqmAlQawmi::Identifier.parse("§9001011234567")
  rescue PublicProjects::MisrAlRaqmAlQawmi::Error => e
    e
  end
error.kind # => :characters
error.message # => "characters that cannot appear in this identifier"
PublicProjects::MisrAlRaqmAlQawmi.describe(:characters) # => "characters that cannot appear in this identifier"

PublicProjects::MisrAlRaqmAlQawmi::Identifier.try_parse("§9001011234567") # => nil
```

## Examples

Every row below is a test in this package.

| Input | Result |
|---|---|
| `29001011234567` | `nil` |
| `19001011234567` | `:structure` |
| `29002301234567` | `:date` |
| `29001019934567` | `:structure` |
| `2900101123456` | `:length` |
| `§9001011234567` | `:characters` |

## Format

Fourteen digits. The first digit encodes century of birth (2 for 1900-1999, 3 for 2000-2099); the next six encode date of birth (YYMMDD); the next two encode governorate of birth/registration; the next four are a serial number whose own parity encodes sex (odd male, even female); the fourteenth digit is a check digit.

## Validation rules

Fourteen digits: a century digit (2 for the 1900s, 3 for the 2000s), YYMMDD, a two-digit governorate code, a four-digit serial and a final digit. The check-digit algorithm is not published, so the century, the date and the governorate are checked.

The rules run in order, and the first one broken is reported:

| Kind | Meaning for this identifier | Example input |
|---|---|---|
| `:characters` | a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol | `§9001011234567` |
| `:length` | too few or too many characters once separators are removed | `2900101123456` |
| `:structure` | a rule of the scheme is broken, such as an unassigned prefix, a reserved block, a region code that does not exist, or a serial that is never issued | `19001011234567` |
| `:date` | the embedded date of birth is not a real calendar date | `29002301234567` |

Nothing is repaired: a value is never trimmed, padded, re-cased or guessed. A value that breaks a
rule is reported, so the person who typed it can correct it.

## API

| Item | Purpose |
|---|---|
| `PublicProjects::MisrAlRaqmAlQawmi.validate(value) -> Symbol or nil` | Check a value; on failure, name the rule it broke. |
| `PublicProjects::MisrAlRaqmAlQawmi.valid?(value) -> true or false` | Check a value when only yes or no matters. |
| `PublicProjects::MisrAlRaqmAlQawmi.compact(value) -> String` | The normalized form that is validated and stored. |
| `PublicProjects::MisrAlRaqmAlQawmi.describe(kind) -> String` | A fixed description of an error kind. |
| `PublicProjects::MisrAlRaqmAlQawmi::Identifier` | A validated, frozen value: `.parse(value)` or `.new(value)` (raise `Error`), `.try_parse(value)` (returns `nil`), `#value`, `#to_s`; `==`, `eql?`, `hash` and `<=>` use the compact form. |
| `PublicProjects::MisrAlRaqmAlQawmi::Error` | Raised by `parse`; `#kind` names the rule (`:characters`, `:length`, `:checksum`, `:date`, `:structure`). Subclass of `ArgumentError`. |
| `PublicProjects::MisrAlRaqmAlQawmi::KINDS` | The five error kinds, in order. |

A value that is not a `String` is a programming error, not invalid data: every function raises `TypeError` for it. Input is read as UTF-8: a string in another encoding is converted, and invalid bytes never raise (they are reported as `:characters` like any other character outside the scheme). Full documentation is in the YARD comments (`yard doc`).

## Design

- **Specification first.** [spec/index.md](spec/index.md) is the contract. A change to a rule
  changes the spec, the code, the YARD documentation comments and the tests together.
- **Report, never repair.** Invalid input is reported, not corrected.
- **Total.** Validation returns for every string, including empty strings and any Unicode. A
  test feeds it multi-byte characters at every position.
- **Standalone.** No runtime dependencies, and no code shared with the other identifier
  packages in its family: it carries its own copy of every helper it uses.
- **Strict.** Warning-free under `ruby -w`; frozen string literals; ASCII-only character tests (explicit ranges such as `[0-9]`, never `[[:digit:]]`, which accepts other scripts), as the Rust crate's byte tests.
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
rake test               # unit tests, worked examples and the README examples
ruby -wc lib/**/*.rb     # syntax and warnings
gem build *.gemspec
```

## References

- [Egyptian National Identity Card](https://en.wikipedia.org/wiki/Egyptian_National_Identity_Card)
- [Specification](spec/index.md)
- Lily Design System `misr-al-raqm-al-qawmi-input` and `misr-al-raqm-al-qawmi-view` components, whose documented format
  and validator this package follows.

## License

MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, CC-BY-SA-4.0; see [LICENSE.md](LICENSE.md).
