// ==== misr-al-raqm-al-qawmi
private static E? ValidateCompact(string s)
{
    // Governorate codes used in the national ID: 01-04 are the urban governorates (Cairo,
    // Alexandria, Port Said, Suez), 11-19 Lower Egypt, 21-29 Upper Egypt, 31-35 the frontier
    // governorates, and 88 for people born abroad.
    int[] governorates =
    [
        1, 2, 3, 4, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 25, 26, 27, 28, 29, 31, 32,
        33, 34, 35, 88,
    ];
    // Digits only (else Characters), fourteen of them (else Length).
    if (CheckDigits(s, 14) is { } shape)
    {
        return shape;
    }
    // Position 0 is the century of birth: 2 for 1900-1999, 3 for 2000-2099. Other values are
    // not issued, so they are a Structure error.
    int century;
    if (s[0] == '2')
    {
        century = 1900;
    }
    else if (s[0] == '3')
    {
        century = 2000;
    }
    else
    {
        return E.Structure;
    }
    // Positions 1-6 are YYMMDD; combined with the century they must be a real date.
    if (!IsCalendarDate(century + Field(s[1..3]), Field(s[3..5]), Field(s[5..7])))
    {
        return E.Date;
    }
    // Positions 7-8 are the governorate of birth, which must be in the table. The serial
    // (9-12) is free and the final digit is not checked because its algorithm is unpublished.
    return Array.IndexOf(governorates, Field(s[7..9])) >= 0 ? null : E.Structure;
}
// TESTS
/// <summary>Checks century, date and governorate.</summary>
[Fact]
public void ChecksCenturyDateAndGovernorate()
{
    // Century digit 1 is not issued.
    Assert.Equal(E.Structure, Id.Validate("19001011234567"));
    // 30 February 1990 is not a real date.
    Assert.Equal(E.Date, Id.Validate("29002301234567"));
    // Governorate 99 does not exist.
    Assert.Equal(E.Structure, Id.Validate("29001019934567"));
}

/// <summary>Covers worked cases.</summary>
[Fact]
public void CoversWorkedCases()
{
    Assert.Equal(E.Length, Id.Validate("2900101123456"));
}
