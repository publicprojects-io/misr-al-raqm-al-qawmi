# ==== misr-al-raqm-al-qawmi
def _validate_compact(s: str) -> ErrorKind | None:
    # Governorate codes used in the national ID: 01-04 are the urban governorates (Cairo,
    # Alexandria, Port Said, Suez), 11-19 Lower Egypt, 21-29 Upper Egypt, 31-35 the frontier
    # governorates, and 88 for people born abroad.
    governorates = (
        1, 2, 3, 4, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 25, 26, 27, 28, 29, 31,
        32, 33, 34, 35, 88
    )
    # Digits only (else Characters), fourteen of them (else Length).
    shape = _check_digits(s, 14)
    if shape is not None:
        return shape
    # Position 0 is the century of birth: 2 for 1900-1999, 3 for 2000-2099. Other values are
    # not issued, so they are a Structure error.
    if s[0] == "2":
        century = 1900
    elif s[0] == "3":
        century = 2000
    else:
        return ErrorKind.STRUCTURE
    # Positions 1-6 are YYMMDD; combined with the century they must be a real date.
    if not _is_calendar_date(century + _field(s[1:3]), _field(s[3:5]), _field(s[5:7])):
        return ErrorKind.DATE
    # Positions 7-8 are the governorate of birth, which must be in the table. The serial
    # (9-12) is free and the final digit is not checked because its algorithm is unpublished.
    return None if _field(s[7:9]) in governorates else ErrorKind.STRUCTURE
# TESTS
def test_checks_century_date_and_governorate() -> None:
    # Century digit 1 is not issued.
    expect("19001011234567", ErrorKind.STRUCTURE)
    # 30 February 1990 is not a real date.
    expect("29002301234567", ErrorKind.DATE)
    # Governorate 99 does not exist.
    expect("29001019934567", ErrorKind.STRUCTURE)


def test_covers_worked_cases() -> None:
    expect("2900101123456", ErrorKind.LENGTH)
