# National Number (Egypt)

Validate the **National Number** of **Egypt** — الرقم القومي (Al-Raqm Al-Qawmi) (مصر (Miṣr)) across
15 programming languages, backed by a single language-neutral specification.

## At a glance

| | |
|---|---|
| Country | Egypt (مصر (Miṣr)), ISO 3166 code `EG` |
| Identifier | National Number |
| Native name | الرقم القومي (Al-Raqm Al-Qawmi) |
| Example | `29001011234567` (compact form `29001011234567`) |
| Check digit | none published; format rules only |
| Error kinds reported | `Characters`, `Length`, `Structure`, `Date` |

Fourteen digits. The first digit encodes century of birth (2 for 1900-1999, 3 for 2000-2099); the next six encode date of birth (YYMMDD); the next two encode governorate of birth/registration; the next four are a serial number whose own parity encodes sex (odd male, even female); the fourteenth digit is a check digit.

**Where to find it:** Printed on the Egyptian National Identity Card (بطاقة الرقم القومي) issued by Egypt's Civil Status Organization, and required for both public and private health-insurance and healthcare-facility registration.

## Format and validation rules

**Format:** Fourteen digits. The first digit encodes century of birth (2 for 1900-1999, 3 for 2000-2099); the next six encode date of birth (YYMMDD); the next two encode governorate of birth/registration; the next four are a serial number whose own parity encodes sex (odd male, even female); the fourteenth digit is a check digit.

**Rules:** Fourteen digits: a century digit (2 for the 1900s, 3 for the 2000s), YYMMDD, a two-digit governorate code, a four-digit serial and a final digit. The check-digit algorithm is not published, so the century, the date and the governorate are checked.

Validation is not verification: a valid value is well formed, not proof that the identifier was
issued or belongs to a particular person.

## Specification

- [Language-neutral specification](../specifications/misr-al-raqm-al-qawmi-with-specifications/spec/index.md)
- [Algorithm (pseudocode)](../specifications/misr-al-raqm-al-qawmi-with-specifications/spec/algorithm.md)
- [Test vectors (JSON)](../specifications/misr-al-raqm-al-qawmi-with-specifications/test-vectors.json)
- [Egyptian National Identity Card](https://en.wikipedia.org/wiki/Egyptian_National_Identity_Card)

## Implementations

Every package is standalone, has zero runtime dependencies, and agrees with the Rust reference
crate on every input:

| Language | Package | Documentation | Package spec |
|---|---|---|---|
| C | [`misr-al-raqm-al-qawmi-c`](misr-al-raqm-al-qawmi-c/) | [README](misr-al-raqm-al-qawmi-c/README.md) | [spec](misr-al-raqm-al-qawmi-c/spec/index.md) |
| C++ | [`misr-al-raqm-al-qawmi-cpp`](misr-al-raqm-al-qawmi-cpp/) | [README](misr-al-raqm-al-qawmi-cpp/README.md) | [spec](misr-al-raqm-al-qawmi-cpp/spec/index.md) |
| C# | [`misr-al-raqm-al-qawmi-csharp`](misr-al-raqm-al-qawmi-csharp/) | [README](misr-al-raqm-al-qawmi-csharp/README.md) | [spec](misr-al-raqm-al-qawmi-csharp/spec/index.md) |
| Elixir | [`misr-al-raqm-al-qawmi-elixir`](misr-al-raqm-al-qawmi-elixir/) | [README](misr-al-raqm-al-qawmi-elixir/README.md) | [spec](misr-al-raqm-al-qawmi-elixir/spec/index.md) |
| Go | [`misr-al-raqm-al-qawmi-go`](misr-al-raqm-al-qawmi-go/) | [README](misr-al-raqm-al-qawmi-go/README.md) | [spec](misr-al-raqm-al-qawmi-go/spec/index.md) |
| Java | [`misr-al-raqm-al-qawmi-java`](misr-al-raqm-al-qawmi-java/) | [README](misr-al-raqm-al-qawmi-java/README.md) | [spec](misr-al-raqm-al-qawmi-java/spec/index.md) |
| JavaScript | [`misr-al-raqm-al-qawmi-javascript`](misr-al-raqm-al-qawmi-javascript/) | [README](misr-al-raqm-al-qawmi-javascript/README.md) | [spec](misr-al-raqm-al-qawmi-javascript/spec/index.md) |
| Kotlin | [`misr-al-raqm-al-qawmi-kotlin`](misr-al-raqm-al-qawmi-kotlin/) | [README](misr-al-raqm-al-qawmi-kotlin/README.md) | [spec](misr-al-raqm-al-qawmi-kotlin/spec/index.md) |
| PHP | [`misr-al-raqm-al-qawmi-php`](misr-al-raqm-al-qawmi-php/) | [README](misr-al-raqm-al-qawmi-php/README.md) | [spec](misr-al-raqm-al-qawmi-php/spec/index.md) |
| Python | [`misr-al-raqm-al-qawmi-python`](misr-al-raqm-al-qawmi-python/) | [README](misr-al-raqm-al-qawmi-python/README.md) | [spec](misr-al-raqm-al-qawmi-python/spec/index.md) |
| Ruby | [`misr-al-raqm-al-qawmi-ruby`](misr-al-raqm-al-qawmi-ruby/) | [README](misr-al-raqm-al-qawmi-ruby/README.md) | [spec](misr-al-raqm-al-qawmi-ruby/spec/index.md) |
| Rust | [`misr-al-raqm-al-qawmi-rust`](misr-al-raqm-al-qawmi-rust/) | [README](misr-al-raqm-al-qawmi-rust/README.md) | [spec](misr-al-raqm-al-qawmi-rust/spec/index.md) |
| Swift | [`misr-al-raqm-al-qawmi-swift`](misr-al-raqm-al-qawmi-swift/) | [README](misr-al-raqm-al-qawmi-swift/README.md) | [spec](misr-al-raqm-al-qawmi-swift/spec/index.md) |
| TypeScript | [`misr-al-raqm-al-qawmi-typescript`](misr-al-raqm-al-qawmi-typescript/) | [README](misr-al-raqm-al-qawmi-typescript/README.md) | [spec](misr-al-raqm-al-qawmi-typescript/spec/index.md) |
| Zig | [`misr-al-raqm-al-qawmi-zig`](misr-al-raqm-al-qawmi-zig/) | [README](misr-al-raqm-al-qawmi-zig/README.md) | [spec](misr-al-raqm-al-qawmi-zig/spec/index.md) |

## Privacy and security

A national identifier is personal data. Validate it at the point of entry, store it only where
needed, and keep it out of logs, URLs, analytics, and error messages. None of these packages log,
store, or transmit input, and their errors carry no part of the rejected value.

## License

MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, CC-BY-SA-4.0; see [LICENSE.md](../LICENSE.md).
