# PublicProjects.MisrAlRaqmAlQawmi

Validate the **National Number** of **Egypt** — الرقم القومي (Al-Raqm Al-Qawmi) (مصر (Miṣr)) — in C#.

- No runtime dependencies.
- One function to check a value, one type to carry a checked value.
- Every error names the rule that failed.
- Rules and worked examples are written down in a [specification](spec/index.md).
- The C# twin of the Rust crate [`misr-al-raqm-al-qawmi`](https://github.com/publicprojects-io/misr-al-raqm-al-qawmi/tree/main/implementations/rust): same rules, same results.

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
dotnet add package PublicProjects.MisrAlRaqmAlQawmi
```

The package targets .NET 8 or later. Everything is in the `PublicProjects` namespace, under names unique to this identifier, so it can be used alongside the other identifier packages of this family.

## Quick start

```csharp
using PublicProjects;

// A well-formed value passes.
MisrAlRaqmAlQawmi.Validate("29001011234567"); // null
MisrAlRaqmAlQawmi.IsValid("29001011234567"); // true

// A malformed value fails with the rule it broke.
MisrAlRaqmAlQawmi.Validate("\u00a79001011234567"); // MisrAlRaqmAlQawmiError.Characters
```

## Tutorial

### 1. Validate what the user typed

```csharp
using PublicProjects;
using Xunit;

var typed = "29001011234567";
if (MisrAlRaqmAlQawmi.Validate(typed) is null)
{
    // Accept the value.
}
Assert.True(MisrAlRaqmAlQawmi.IsValid(typed));
```

### 2. Tell the user what is wrong

```csharp
using PublicProjects;
using Xunit;

static string Message(MisrAlRaqmAlQawmiError error) => error switch
{
        MisrAlRaqmAlQawmiError.Characters => "This number contains characters that are not allowed.",
        MisrAlRaqmAlQawmiError.Length => "This number has the wrong number of characters.",
        MisrAlRaqmAlQawmiError.Checksum => "This number looks mistyped: its check digit does not match.",
        MisrAlRaqmAlQawmiError.Date => "The date of birth in this number is not a real date.",
        MisrAlRaqmAlQawmiError.Structure => "This number does not follow the issuing rules.",
    _ => "This number is not valid.",
};

var error = MisrAlRaqmAlQawmi.Validate("\u00a79001011234567");
Assert.Equal("This number contains characters that are not allowed.", error is { } e ? Message(e) : "");
```

### 3. Keep the validated value

```csharp
using PublicProjects;
using Xunit;

static string Record(MisrAlRaqmAlQawmi id) => $"stored {id.Value.Length} characters";

var id = MisrAlRaqmAlQawmi.Parse("29001011234567");
Assert.Equal("29001011234567", id.Value);
Assert.Equal("stored 14 characters", Record(id));
```

### 4. Normalize before storing

```csharp
using PublicProjects;
using Xunit;

Assert.Equal("29001011234567", MisrAlRaqmAlQawmi.Compact("29001011234567"));
```

### 5. Check many values at once

```csharp
using PublicProjects;
using Xunit;

string[] inputs = ["29001011234567", "\u00a79001011234567", ""];
var accepted = inputs.Where(MisrAlRaqmAlQawmi.IsValid).ToArray();
Assert.Equal(new[] { "29001011234567" }, accepted);

var problems = inputs.Select(MisrAlRaqmAlQawmi.Validate).Where(error => error is not null).ToArray();
Assert.Equal(2, problems.Length);
```

### 6. Catch an invalid value

```csharp
using PublicProjects;
using Xunit;

var thrown = Assert.Throws<MisrAlRaqmAlQawmiException>(() => MisrAlRaqmAlQawmi.Parse("\u00a79001011234567"));
Assert.Equal(MisrAlRaqmAlQawmiError.Characters, thrown.Error);
Assert.False(MisrAlRaqmAlQawmi.TryParse("\u00a79001011234567", out _));
```

## Examples

Every row below is a test in this package.

| Input | Result |
|---|---|
| `29001011234567` | `null` |
| `19001011234567` | `MisrAlRaqmAlQawmiError.Structure` |
| `29002301234567` | `MisrAlRaqmAlQawmiError.Date` |
| `29001019934567` | `MisrAlRaqmAlQawmiError.Structure` |
| `2900101123456` | `MisrAlRaqmAlQawmiError.Length` |
| `§9001011234567` | `MisrAlRaqmAlQawmiError.Characters` |

## Format

Fourteen digits. The first digit encodes century of birth (2 for 1900-1999, 3 for 2000-2099); the next six encode date of birth (YYMMDD); the next two encode governorate of birth/registration; the next four are a serial number whose own parity encodes sex (odd male, even female); the fourteenth digit is a check digit.

## Validation rules

Fourteen digits: a century digit (2 for the 1900s, 3 for the 2000s), YYMMDD, a two-digit governorate code, a four-digit serial and a final digit. The check-digit algorithm is not published, so the century, the date and the governorate are checked.

The rules run in order, and the first one broken is reported:

| Kind | Meaning for this identifier | Example input |
|---|---|---|
| `MisrAlRaqmAlQawmiError.Characters` | a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol | `§9001011234567` |
| `MisrAlRaqmAlQawmiError.Length` | too few or too many characters once separators are removed | `2900101123456` |
| `MisrAlRaqmAlQawmiError.Structure` | a rule of the scheme is broken, such as an unassigned prefix, a reserved block, a region code that does not exist, or a serial that is never issued | `19001011234567` |
| `MisrAlRaqmAlQawmiError.Date` | the embedded date of birth is not a real calendar date | `29002301234567` |

Nothing is repaired: a value is never trimmed, padded, re-cased or guessed. A value that breaks a
rule is reported, so the person who typed it can correct it.

## API

| Item | Purpose |
|---|---|
| `MisrAlRaqmAlQawmi.Validate(string) : MisrAlRaqmAlQawmiError?` | Check a value; on failure, name the rule it broke. |
| `MisrAlRaqmAlQawmi.IsValid(string?) : bool` | Check a value when only yes or no matters. |
| `MisrAlRaqmAlQawmi.Compact(string) : string` | The normalized form that is validated and stored. |
| `MisrAlRaqmAlQawmi` | A validated value: `Parse` (throws), `TryParse`, `Value`, `ToString`, equality; implements `IParsable`. |
| `MisrAlRaqmAlQawmiError` | `Characters`, `Length`, `Checksum`, `Date`, `Structure`. |
| `MisrAlRaqmAlQawmi.Describe(MisrAlRaqmAlQawmiError) : string` | A fixed description of each error kind. |
| `MisrAlRaqmAlQawmiException` | Thrown by `Parse`; `Error` names the rule. Extends `FormatException`. |

A null string is a programming error, not invalid data: `Validate`, `Compact` and `Parse` throw `ArgumentNullException`, while `IsValid` and `TryParse` return false. Full documentation is in the XML documentation comments.

## Design

- **Specification first.** [spec/index.md](spec/index.md) is the contract. A change to a rule
  changes the spec, the code, the XML documentation and the tests together.
- **Report, never repair.** Invalid input is reported, not corrected.
- **Total.** Validation returns for every string, including empty strings and any Unicode. A
  test feeds it multi-byte characters at every position.
- **Standalone.** No runtime dependencies, and no code shared with the other identifier
  packages in its family: it carries its own copy of every helper it uses.
- **Strict.** Nullable reference types, warnings as errors, and the recommended .NET analyzers; trimming- and AOT-compatible.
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
dotnet test     # unit tests, worked examples and the README examples
dotnet pack -c Release
```

## References

- [Egyptian National Identity Card](https://en.wikipedia.org/wiki/Egyptian_National_Identity_Card)
- [Specification](spec/index.md)
- Lily Design System `misr-al-raqm-al-qawmi-input` and `misr-al-raqm-al-qawmi-view` components, whose documented format
  and validator this package follows.

## License

MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, CC-BY-SA-4.0; see [LICENSE.md](LICENSE.md).
