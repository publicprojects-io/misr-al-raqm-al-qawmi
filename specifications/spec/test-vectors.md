---
title: "Test vectors: National Number (Egypt)"
identifier: misr-al-raqm-al-qawmi
version: 0.1.1
status: accepted
---

# Test vectors: National Number (Egypt)

Every row is a test that an implementation MUST pass ([REQ-30](requirements.md#req-30),
[REQ-31](requirements.md#req-31)). The same vectors are in
[test-vectors.json](../test-vectors.json). Each comes from the reference implementation's
documentation and tests and is checked against it. Inputs are shown in backticks;
"(empty string)" is the empty string, and `\|` stands for a vertical bar.

## Worked examples

`Expected` is `Ok` (valid) or the error kind `validate(input)` reports. `Compact form` is
`compact(input)`.

| ID | Input | Expected | Compact form |
|---|---|---|---|
| <a id="tv-1"></a>TV-1 | `29001011234567` | `Ok` | `29001011234567` |
| <a id="tv-2"></a>TV-2 | `19001011234567` | `Structure` | `19001011234567` |
| <a id="tv-3"></a>TV-3 | `29002301234567` | `Date` | `29002301234567` |
| <a id="tv-4"></a>TV-4 | `29001019934567` | `Structure` | `29001019934567` |
| <a id="tv-5"></a>TV-5 | `2900101123456` | `Length` | `2900101123456` |
| <a id="tv-6"></a>TV-6 | `§9001011234567` | `Characters` | `§9001011234567` |

## Compact examples

| ID | Input | `compact(input)` |
|---|---|---|
| <a id="cv-1"></a>CV-1 | `29001011234567` | `29001011234567` |
