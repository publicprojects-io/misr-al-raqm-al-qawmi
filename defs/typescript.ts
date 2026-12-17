// ==== misr-al-raqm-al-qawmi
function validateCompact(s: string): ErrorKind | null {
    // Governorate codes used in the national ID: 01-04 are the urban governorates (Cairo,
    // Alexandria, Port Said, Suez), 11-19 Lower Egypt, 21-29 Upper Egypt, 31-35 the frontier
    // governorates, and 88 for people born abroad.
    const GOVERNORATES = [
        1, 2, 3, 4, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 25, 26, 27, 28, 29, 31, 32,
        33, 34, 35, 88,
    ];
    // Digits only (else Characters), fourteen of them (else Length).
    const e = checkDigits(s, [14]);
    if (e) return e;
    // Position 0 is the century of birth: 2 for 1900-1999, 3 for 2000-2099. Other values are
    // not issued, so they are a Structure error.
    let century: number;
    switch (s[0]) {
        case "2":
            century = 1900;
            break;
        case "3":
            century = 2000;
            break;
        default:
            return "Structure";
    }
    // Positions 1-6 are YYMMDD; combined with the century they must be a real date.
    if (!isCalendarDate(century + field(s.slice(1, 3)), field(s.slice(3, 5)), field(s.slice(5, 7)))) return "Date";
    // Positions 7-8 are the governorate of birth, which must be in the table. The serial
    // (9-12) is free and the final digit is not checked because its algorithm is unpublished.
    return GOVERNORATES.includes(field(s.slice(7, 9))) ? null : "Structure";
}
// TESTS
test("checks century date and governorate", () => {
    // Century digit 1 is not issued.
    expect(validate("19001011234567")).toEqual({ valid: false, error: "Structure" });
    // 30 February 1990 is not a real date.
    expect(validate("29002301234567")).toEqual({ valid: false, error: "Date" });
    // Governorate 99 does not exist.
    expect(validate("29001019934567")).toEqual({ valid: false, error: "Structure" });
});

test("covers worked cases", () => {
    expect(validate("2900101123456")).toEqual({ valid: false, error: "Length" });
});
