# ==== misr-al-raqm-al-qawmi
def validate_compact(s)
  # Governorate codes used in the national ID: 01-04 are the urban governorates (Cairo,
  # Alexandria, Port Said, Suez), 11-19 Lower Egypt, 21-29 Upper Egypt, 31-35 the frontier
  # governorates, and 88 for people born abroad.
  governorates = [
    1, 2, 3, 4, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 25, 26, 27, 28, 29,
    31, 32, 33, 34, 35, 88
  ]
  # Digits only (else Characters), fourteen of them (else Length).
  shape = check_digits(s, 14)
  return shape if shape

  # Position 0 is the century of birth: 2 for 1900-1999, 3 for 2000-2099. Other values are
  # not issued, so they are a Structure error.
  century =
    case s[0]
    when "2" then 1900
    when "3" then 2000
    else return :structure
    end
  # Positions 1-6 are YYMMDD; combined with the century they must be a real date.
  date = is_calendar_date(century + field(s[1...3]), field(s[3...5]), field(s[5...7]))
  return :date unless date

  # Positions 7-8 are the governorate of birth, which must be in the table. The serial
  # (9-12) is free and the final digit is not checked because its algorithm is unpublished.
  governorates.include?(field(s[7...9])) ? nil : :structure
end
# TESTS
def test_checks_century_date_and_governorate
  # Century digit 1 is not issued.
  assert_kind "19001011234567", :structure
  # 30 February 1990 is not a real date.
  assert_kind "29002301234567", :date
  # Governorate 99 does not exist.
  assert_kind "29001019934567", :structure
end

def test_covers_worked_cases
  assert_kind "2900101123456", :length
end
