# ==== misr-al-raqm-al-qawmi
defp validate_compact(s) do
  # Governorate codes used in the national ID: 01-04 are the urban governorates (Cairo,
  # Alexandria, Port Said, Suez), 11-19 Lower Egypt, 21-29 Upper Egypt, 31-35 the frontier
  # governorates, and 88 for people born abroad.
  governorates = [
    1, 2, 3, 4, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 25, 26, 27, 28, 29, 31, 32,
    33, 34, 35, 88
  ]

  # Digits only (else Characters), fourteen of them (else Length).
  with :ok <- check_digits(s, [14]) do
    # Position 0 is the century of birth: 2 for 1900-1999, 3 for 2000-2099. Other values are
    # not issued, so they are a Structure error.
    century =
      case :binary.at(s, 0) do
        ?2 -> 1900
        ?3 -> 2000
        _ -> nil
      end

    cond do
      century == nil ->
        {:error, :structure}

      # Positions 1-6 are YYMMDD; combined with the century they must be a real date.
      not is_calendar_date(
        century + field(binary_part(s, 1, 2)),
        field(binary_part(s, 3, 2)),
        field(binary_part(s, 5, 2))
      ) ->
        {:error, :date}

      # Positions 7-8 are the governorate of birth, which must be in the table. The serial
      # (9-12) is free and the final digit is not checked because its algorithm is unpublished.
      field(binary_part(s, 7, 2)) in governorates ->
        :ok

      true ->
        {:error, :structure}
    end
  end
end
# TESTS
test "checks century date and governorate" do
  # Century digit 1 is not issued.
  expect("19001011234567", :structure)
  # 30 February 1990 is not a real date.
  expect("29002301234567", :date)
  # Governorate 99 does not exist.
  expect("29001019934567", :structure)
end

test "covers worked cases" do
  expect("2900101123456", :length)
end
