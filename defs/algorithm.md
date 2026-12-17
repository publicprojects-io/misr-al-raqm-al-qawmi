## Steps

The input `s` is the compact form of the value (see [Normalization](format.md#normalization)).

The final check digit's algorithm is not published, so it is not checked; the century, the
date of birth and the governorate are.

1. **Characters and length.** Every character of `s` must be an ASCII digit, else report
   `Characters`; `len(s)` must be 14, else report `Length`. This is `check_digits(s, [14])`.
2. **Century.** `s[0]` must be `2` (1900) or `3` (2000), else report `Structure`.
3. **Date.** `is_calendar_date(century + field(s[1..3]), field(s[3..5]), field(s[5..7]))`
   (YYMMDD) must hold, else report `Date`.
4. **Governorate.** `field(s[7..9])` must be in the governorate table below, else report
   `Structure`.
5. Accept.

## Pseudocode

```text
function validate_compact(s):
    GOVERNORATES = [1, 2, 3, 4, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 25, 26, 27,
                    28, 29, 31, 32, 33, 34, 35, 88]
    check_digits(s, [14])                                      # Characters, Length
    if s[0] == "2": century = 1900
    else if s[0] == "3": century = 2000
    else: report Structure                                     # Structure
    if not is_calendar_date(century + field(s[1..3]), field(s[3..5]), field(s[5..7])):
        report Date                                            # Date
    if field(s[7..9]) not in GOVERNORATES:
        report Structure                                       # Structure
    accept
```

## Notes

- Governorate codes: 01-04 the urban governorates (Cairo, Alexandria, Port Said, Suez), 11-19
  Lower Egypt, 21-29 Upper Egypt, 31-35 the frontier governorates, 88 born abroad.
- The date is checked before the governorate, so a bad date with a bad governorate is `Date`.
- `s[9..13]` (serial) and `s[13]` (final digit) are not checked.
- Examples: `19001011234567` is `Structure`, `29002301234567` (30 February) is `Date`,
  `29001019934567` (governorate 99) is `Structure`.
- Non-ASCII input fails step 1, so it is always `Characters`; so is the empty string.
