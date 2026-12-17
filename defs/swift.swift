// ==== misr-al-raqm-al-qawmi
private func validateCompact(_ s: [UInt8]) -> ErrorKind? {
    // Governorate codes used in the national ID: 01-04 are the urban governorates (Cairo,
    // Alexandria, Port Said, Suez), 11-19 Lower Egypt, 21-29 Upper Egypt, 31-35 the frontier
    // governorates, and 88 for people born abroad.
    let governorates = [
        1, 2, 3, 4, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 25, 26, 27, 28, 29, 31, 32,
        33, 34, 35, 88,
    ]
    // Digits only (else Characters), fourteen of them (else Length).
    if let e = checkDigits(s, 14) {
        return e
    }
    // Position 0 is the century of birth: 2 for 1900-1999, 3 for 2000-2099. Other values are
    // not issued, so they are a Structure error.
    let century: Int
    switch s[0] {
    case UInt8(ascii: "2"):
        century = 1900
    case UInt8(ascii: "3"):
        century = 2000
    default:
        return .structure
    }
    // Positions 1-6 are YYMMDD; combined with the century they must be a real date.
    if !isCalendarDate(century + field(s[1..<3]), field(s[3..<5]), field(s[5..<7])) {
        return .date
    }
    // Positions 7-8 are the governorate of birth, which must be in the table. The serial
    // (9-12) is free and the final digit is not checked because its algorithm is unpublished.
    if governorates.contains(field(s[7..<9])) {
        return nil
    }
    return .structure
}
// TESTS
func testChecksCenturyDateAndGovernorate() {
    // Century digit 1 is not issued.
    expect("19001011234567", .structure)
    // 30 February 1990 is not a real date.
    expect("29002301234567", .date)
    // Governorate 99 does not exist.
    expect("29001019934567", .structure)
}

func testCoversWorkedCases() {
    expect("2900101123456", .length)
}
