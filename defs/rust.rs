// ==== misr-al-raqm-al-qawmi
// EXAMPLE: "29001011234567"
/// Fourteen digits: a century digit (2 for the 1900s, 3 for the 2000s), YYMMDD, a two-digit
/// governorate code, a four-digit serial and a final digit. The check-digit algorithm is not
/// published, so the century, the date and the governorate are checked.
fn validate_compact(s: &str) -> Result<(), E> {
    // Governorate codes used in the national ID: 01-04 are the urban governorates (Cairo,
    // Alexandria, Port Said, Suez), 11-19 Lower Egypt, 21-29 Upper Egypt, 31-35 the frontier
    // governorates, and 88 for people born abroad.
    const GOVERNORATES: [u32; 28] = [
        1, 2, 3, 4, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 25, 26, 27, 28, 29, 31, 32,
        33, 34, 35, 88,
    ];
    // Digits only (else Characters), fourteen of them (else Length).
    check_digits(s, &[14])?;
    // Position 0 is the century of birth: 2 for 1900-1999, 3 for 2000-2099. Other values are
    // not issued, so they are a Structure error.
    let century = match s.as_bytes()[0] {
        b'2' => 1900,
        b'3' => 2000,
        _ => return Err(E::Structure),
    };
    // Positions 1-6 are YYMMDD; combined with the century they must be a real date.
    if !is_calendar_date(century + field(&s[1..3]), field(&s[3..5]), field(&s[5..7])) {
        return Err(E::Date);
    }
    // Positions 7-8 are the governorate of birth, which must be in the table. The serial
    // (9-12) is free and the final digit is not checked because its algorithm is unpublished.
    if GOVERNORATES.contains(&field(&s[7..9])) { Ok(()) } else { Err(E::Structure) }
}
// TESTS
#[test]
fn checks_century_date_and_governorate() {
    // Century digit 1 is not issued.
    assert_eq!(validate("19001011234567"), Err(E::Structure));
    // 30 February 1990 is not a real date.
    assert_eq!(validate("29002301234567"), Err(E::Date));
    // Governorate 99 does not exist.
    assert_eq!(validate("29001019934567"), Err(E::Structure));
}

#[test]
fn covers_worked_cases() {
    assert_eq!(validate("2900101123456"), Err(E::Length));
}
