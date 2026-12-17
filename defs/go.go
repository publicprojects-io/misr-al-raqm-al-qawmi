// ==== misr-al-raqm-al-qawmi
func validateCompact(s string) ErrorKind {
	// Governorate codes used in the national ID: 01-04 are the urban governorates (Cairo,
	// Alexandria, Port Said, Suez), 11-19 Lower Egypt, 21-29 Upper Egypt, 31-35 the frontier
	// governorates, and 88 for people born abroad.
	governorates := [28]int{
		1, 2, 3, 4, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 25, 26, 27, 28, 29, 31, 32,
		33, 34, 35, 88,
	}
	// Digits only (else Characters), fourteen of them (else Length).
	if e := checkDigits(s, 14); e != none {
		return e
	}
	// Position 0 is the century of birth: 2 for 1900-1999, 3 for 2000-2099. Other values are
	// not issued, so they are a Structure error.
	var century int
	switch s[0] {
	case '2':
		century = 1900
	case '3':
		century = 2000
	default:
		return Structure
	}
	// Positions 1-6 are YYMMDD; combined with the century they must be a real date.
	if !isCalendarDate(century+field(s[1:3]), field(s[3:5]), field(s[5:7])) {
		return Date
	}
	// Positions 7-8 are the governorate of birth, which must be in the table. The serial
	// (9-12) is free and the final digit is not checked because its algorithm is unpublished.
	code := field(s[7:9])
	for _, g := range governorates {
		if g == code {
			return none
		}
	}
	return Structure
}
// TESTS
func TestChecksCenturyDateAndGovernorate(t *testing.T) {
	// Century digit 1 is not issued.
	expect(t, "19001011234567", Structure)
	// 30 February 1990 is not a real date.
	expect(t, "29002301234567", Date)
	// Governorate 99 does not exist.
	expect(t, "29001019934567", Structure)
}

func TestCoversWorkedCases(t *testing.T) {
	expect(t, "2900101123456", Length)
}
