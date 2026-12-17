---
title: "Identifier: National Number (Egypt)"
identifier: misr-al-raqm-al-qawmi
version: 0.1.1
status: accepted
---

# Identifier: National Number (Egypt)

| | |
|---|---|
| Country | Egypt |
| Country (native) | مصر (Miṣr) |
| ISO 3166 code | `EG` |
| Identifier | National Number |
| Native name | الرقم القومي (Al-Raqm Al-Qawmi) |
| Check digit | none published; format rules only |
| Error kinds reported | `Characters`, `Length`, `Structure`, `Date` |

## Description

Fourteen digits. The first digit encodes century of birth (2 for 1900-1999, 3 for 2000-2099); the next six encode date of birth (YYMMDD); the next two encode governorate of birth/registration; the next four are a serial number whose own parity encodes sex (odd male, even female); the fourteenth digit is a check digit.

## Where it is found

Printed on the Egyptian National Identity Card (بطاقة الرقم القومي) issued by Egypt's Civil Status Organization, and required for both public and private health-insurance and healthcare-facility registration.

## Validation is not verification

A value that passes `validate` is well formed. Only the issuing authority can say whether it was
issued, whether it is current, and to whom it belongs.

## References

- [Egyptian National Identity Card](https://en.wikipedia.org/wiki/Egyptian_National_Identity_Card)
- Lily Design System `misr-al-raqm-al-qawmi-input` and `misr-al-raqm-al-qawmi-view` components, whose documented format
  and validator the family follows.
- The reference implementation, the Rust crate [`misr-al-raqm-al-qawmi`](https://github.com/publicprojects-io/misr-al-raqm-al-qawmi/tree/main/implementations/rust).
