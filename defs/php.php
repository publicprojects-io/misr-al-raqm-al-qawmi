// ==== misr-al-raqm-al-qawmi
private static function validateCompact(string $s): ?ErrorKind
{
    // Governorate codes used in the national ID: 01-04 are the urban governorates (Cairo,
    // Alexandria, Port Said, Suez), 11-19 Lower Egypt, 21-29 Upper Egypt, 31-35 the frontier
    // governorates, and 88 for people born abroad.
    $governorates = [
        1, 2, 3, 4, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 25, 26, 27, 28, 29, 31, 32,
        33, 34, 35, 88,
    ];
    // Digits only (else Characters), fourteen of them (else Length).
    $e = self::checkDigits($s, [14]);
    if ($e !== null) {
        return $e;
    }
    // Position 0 is the century of birth: 2 for 1900-1999, 3 for 2000-2099. Other values are
    // not issued, so they are a Structure error.
    if ($s[0] === '2') {
        $century = 1900;
    } elseif ($s[0] === '3') {
        $century = 2000;
    } else {
        return ErrorKind::Structure;
    }
    // Positions 1-6 are YYMMDD; combined with the century they must be a real date.
    if (!self::isCalendarDate($century + self::field(substr($s, 1, 2)), self::field(substr($s, 3, 2)), self::field(substr($s, 5, 2)))) {
        return ErrorKind::Date;
    }
    // Positions 7-8 are the governorate of birth, which must be in the table. The serial
    // (9-12) is free and the final digit is not checked because its algorithm is unpublished.
    return in_array(self::field(substr($s, 7, 2)), $governorates, true) ? null : ErrorKind::Structure;
}
// TESTS
public function testChecksCenturyDateAndGovernorate(): void
{
    // Century digit 1 is not issued.
    $this->expect('19001011234567', ErrorKind::Structure);
    // 30 February 1990 is not a real date.
    $this->expect('29002301234567', ErrorKind::Date);
    // Governorate 99 does not exist.
    $this->expect('29001019934567', ErrorKind::Structure);
}

public function testCoversWorkedCases(): void
{
    $this->expect('2900101123456', ErrorKind::Length);
}
