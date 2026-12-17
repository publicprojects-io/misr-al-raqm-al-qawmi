// ==== misr-al-raqm-al-qawmi
static E validate_compact(const char *s, size_t n) {
    // Governorate codes used in the national ID: 01-04 are the urban governorates (Cairo,
    // Alexandria, Port Said, Suez), 11-19 Lower Egypt, 21-29 Upper Egypt, 31-35 the frontier
    // governorates, and 88 for people born abroad.
    static const uint32_t GOVERNORATES[28] = {
        1, 2, 3, 4, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 25, 26, 27, 28, 29, 31, 32,
        33, 34, 35, 88,
    };
    // Digits only (else Characters), fourteen of them (else Length).
    E r = check_digits(s, n, (const size_t[]){14}, 1);
    if (r != E_OK) {
        return r;
    }
    // Position 0 is the century of birth: 2 for 1900-1999, 3 for 2000-2099. Other values are
    // not issued, so they are a Structure error.
    uint32_t century;
    if (s[0] == '2') {
        century = 1900;
    } else if (s[0] == '3') {
        century = 2000;
    } else {
        return E_STRUCTURE;
    }
    // Positions 1-6 are YYMMDD; combined with the century they must be a real date.
    if (!is_calendar_date(century + field(s + 1, 2), field(s + 3, 2), field(s + 5, 2))) {
        return E_DATE;
    }
    // Positions 7-8 are the governorate of birth, which must be in the table. The serial
    // (9-12) is free and the final digit is not checked because its algorithm is unpublished.
    uint32_t governorate = field(s + 7, 2);
    for (size_t i = 0; i < 28; i++) {
        if (GOVERNORATES[i] == governorate) {
            return E_OK;
        }
    }
    return E_STRUCTURE;
}
// TESTS
static void test_checks_century_date_and_governorate(void) {
    // Century digit 1 is not issued.
    expect("19001011234567", E_STRUCTURE);
    // 30 February 1990 is not a real date.
    expect("29002301234567", E_DATE);
    // Governorate 99 does not exist.
    expect("29001019934567", E_STRUCTURE);
}

static void test_covers_worked_cases(void) {
    expect("2900101123456", E_LENGTH);
}
