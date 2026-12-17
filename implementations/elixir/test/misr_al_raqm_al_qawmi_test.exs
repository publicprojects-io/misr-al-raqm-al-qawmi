defmodule PublicProjects.MisrAlRaqmAlQawmiTest do
  use ExUnit.Case, async: true

  import PublicProjects.MisrAlRaqmAlQawmi
  alias PublicProjects.MisrAlRaqmAlQawmi

  doctest MisrAlRaqmAlQawmi

  # The README's examples, run as doctests so that the README cannot drift from the code.
  doctest_file(Path.expand("../README.md", __DIR__))

  # Every worked example in spec/index.md, with its documented result.
  @worked [
    {"29001011234567", :ok},
    {"19001011234567", :structure},
    {"29002301234567", :date},
    {"29001019934567", :structure},
    {"2900101123456", :length},
    {"§9001011234567", :characters}
  ]

  # Asserts the result of validate/1 for one value; :ok means valid, otherwise the kind.
  defp expect(value, :ok), do: assert(validate(value) == :ok)
  defp expect(value, kind), do: assert(validate(value) == {:error, kind})

  test "example is valid and every constructor agrees" do
    expect("29001011234567", :ok)
    assert valid?("29001011234567")
    assert {:ok, id} = parse("29001011234567")
    assert to_string(id) == compact("29001011234567")
    assert to_string(id) == "29001011234567"
    assert "#{id}" == "29001011234567"
    assert parse(compact("29001011234567")) == {:ok, id}
    assert parse!("29001011234567") == id
  end

  test "worked examples" do
    for {value, want} <- @worked do
      expect(value, want)
      assert valid?(value) == (want == :ok)

      case want do
        :ok -> assert parse(value) == {:ok, %MisrAlRaqmAlQawmi{value: compact(value)}}
        kind -> assert parse(value) == {:error, kind}
      end
    end
  end

  test "compact is idempotent" do
    for {value, want} <- @worked do
      once = compact(value)
      assert compact(once) == once
      expect(once, want)
    end
  end

  test "validation is total" do
    chars = String.codepoints("29001011234567")

    for i <- 0..(length(chars) - 1), r <- ["é", "€", "𝟘", <<0>>, "a", "Z", "-", " "] do
      value = chars |> List.replace_at(i, r) |> Enum.join()
      assert validate(value) == :ok or match?({:error, _}, validate(value))
      assert is_binary(compact(value))
    end

    for i <- 0..(length(chars) - 2)//1, r <- ["é", "ß", "Ñ", "𝟘"] do
      value = Enum.join(Enum.take(chars, i)) <> r <> Enum.join(Enum.drop(chars, i + 2))
      assert validate(value) == :ok or match?({:error, _}, validate(value))
    end

    for n <- 0..39, c <- ["0", "9", "A", "é", "€", "§"] do
      value = String.duplicate(c, n)
      assert validate(value) == :ok or match?({:error, _}, validate(value))
    end

    # An invalid UTF-8 binary is a binary too.
    assert match?({:error, _}, validate(<<0xFF, 0xFE>>))
  end

  test "a non-binary argument is a FunctionClauseError" do
    assert_raise FunctionClauseError, fn -> apply(MisrAlRaqmAlQawmi, :validate, [nil]) end
    assert_raise FunctionClauseError, fn -> apply(MisrAlRaqmAlQawmi, :compact, [123]) end
  end

  test "errors name the rule and never echo the input" do
    assert validate("§9001011234567") == {:error, :characters}
    error = assert_raise MisrAlRaqmAlQawmi.Error, fn -> parse!("§9001011234567") end
    assert error.kind == :characters
    assert Exception.message(error) == "characters that cannot appear in this identifier"
    refute String.contains?(Exception.message(error), "§")
    assert describe(:checksum) == "the check digit or check letter does not match"

    for kind <- [:characters, :length, :checksum, :date, :structure] do
      assert is_binary(describe(kind))
    end
  end

  # Scheme-specific cases, ported from the Rust crate's tests.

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
end
