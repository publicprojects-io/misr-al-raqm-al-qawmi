package io.publicprojects.misr_al_raqm_al_qawmi;

import java.util.Objects;
import java.util.Optional;

/**
 * A National Number (Egypt) that has passed validate, held in its compact form, together with the
 * static methods that validate one.
 *
 * <p>Fourteen digits: a century digit (2 for the 1900s, 3 for the 2000s), YYMMDD, a two-digit
 * governorate code, a four-digit serial and a final digit. The check-digit algorithm is not
 * published, so the century, the date and the governorate are checked.
 *
 * <p>The constructor is private: the only ways to make a value are {@link #parse(String)} and
 * {@link #tryParse(String)}, and both validate first, so holding one proves the value is well
 * formed. Equality uses the compact form, so two spellings of the same identifier are equal.
 *
 * <pre>{@code
 * MisrAlRaqmAlQawmi.validate("29001011234567"); // Optional.empty
 * MisrAlRaqmAlQawmi.parse("29001011234567").value(); // "29001011234567"
 * }</pre>
 */
public final class MisrAlRaqmAlQawmi implements Comparable<MisrAlRaqmAlQawmi> {
    private final String value;

    private MisrAlRaqmAlQawmi(String value) {
        this.value = value;
    }

    /**
     * Validates a National Number (Egypt). The value is first reduced to
     * its {@link #compact(String)} form; the rules then run in order and the first one broken is
     * returned. The errors this identifier can report, in that order:
     *
     * <ul>
     *   <li>{@link ErrorKind#CHARACTERS}: a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol.</li>
     *   <li>{@link ErrorKind#LENGTH}: too few or too many characters once separators are removed.</li>
     *   <li>{@link ErrorKind#STRUCTURE}: a rule of the scheme is broken, such as an unassigned prefix, a reserved block, a region code that does not exist, or a serial that is never issued.</li>
     *   <li>{@link ErrorKind#DATE}: the embedded date of birth is not a real calendar date.</li>
     * </ul>
     *
     * @param value the identifier as typed or stored, with or without separators
     * @return empty when every rule passes, otherwise the first rule broken. A passing value is
     *     well formed; it is not proof that the identifier was issued.
     * @throws NullPointerException if {@code value} is null
     */
    public static Optional<ErrorKind> validate(String value) {
        Objects.requireNonNull(value, "value");
        // Separators are removed first, then the identifier's own rules run on what remains.
        return Optional.ofNullable(validateCompact(compactUnchecked(value)));
    }

    /**
     * True when {@link #validate(String)} accepts the identifier.
     *
     * @param value the identifier as typed or stored
     * @return whether the identifier is well formed
     * @throws NullPointerException if {@code value} is null
     */
    public static boolean isValid(String value) {
        return validate(value).isEmpty();
    }

    /**
     * The identifier with its separators (space, dot, dash, slash) removed; nothing else is
     * touched.
     *
     * <p>{@link #validate(String)} calls this first, and {@link MisrAlRaqmAlQawmi} stores its result. It
     * never fails on a string: validation, not normalization, decides whether a value is
     * acceptable. Applying it twice gives the same result as applying it once.
     *
     * @param value the identifier as typed or stored
     * @return the compact form
     * @throws NullPointerException if {@code value} is null
     */
    public static String compact(String value) {
        Objects.requireNonNull(value, "value");
        return compactUnchecked(value);
    }

    /**
     * Validates the identifier and keeps its {@link #compact(String)} form.
     *
     * @param value the identifier as typed or stored
     * @return the validated identifier
     * @throws IdentifierException naming the first rule broken
     * @throws NullPointerException if {@code value} is null
     */
    public static MisrAlRaqmAlQawmi parse(String value) {
        Objects.requireNonNull(value, "value");
        String normalized = compactUnchecked(value);
        ErrorKind error = validateCompact(normalized);
        if (error != null) {
            throw new IdentifierException(error);
        }
        return new MisrAlRaqmAlQawmi(normalized);
    }

    /**
     * Like {@link #parse(String)}, but returns an empty {@code Optional} instead of throwing
     * for an invalid value.
     *
     * @param value the identifier as typed or stored
     * @return the validated identifier, or empty
     * @throws NullPointerException if {@code value} is null
     */
    public static Optional<MisrAlRaqmAlQawmi> tryParse(String value) {
        Objects.requireNonNull(value, "value");
        String normalized = compactUnchecked(value);
        return validateCompact(normalized) == null ? Optional.of(new MisrAlRaqmAlQawmi(normalized)) : Optional.empty();
    }

    /**
     * The identifier in its {@link #compact(String)} form.
     *
     * @return the compact form
     */
    public String value() {
        return value;
    }

    /** True when both hold the same compact form. */
    @Override
    public boolean equals(Object other) {
        return other instanceof MisrAlRaqmAlQawmi that && value.equals(that.value);
    }

    @Override
    public int hashCode() {
        return value.hashCode();
    }

    /** Orders by the compact form. */
    @Override
    public int compareTo(MisrAlRaqmAlQawmi other) {
        return value.compareTo(other.value);
    }

    /** The {@link #compact(String)} form, without separators. */
    @Override
    public String toString() {
        return value;
    }

    // -----------------------------------------------------------------------------------------
    // The validator. It receives the compact form and applies the scheme's rules in order,
    // returning the first rule broken, or null when every rule passes. It returns exactly what
    // the Rust crate's validator returns for the same input.

    // Governorate codes used in the national ID: 01-04 are the urban governorates (Cairo,
    // Alexandria, Port Said, Suez), 11-19 Lower Egypt, 21-29 Upper Egypt, 31-35 the frontier
    // governorates, and 88 for people born abroad.
    private static final int[] GOVERNORATES = {
        1, 2, 3, 4, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 25, 26, 27, 28, 29, 31, 32,
        33, 34, 35, 88,
    };
    private static ErrorKind validateCompact(String s) {
        // Digits only (else Characters), fourteen of them (else Length).
        ErrorKind shape = checkDigits(s, 14);
        if (shape != null) {
            return shape;
        }
        // Position 0 is the century of birth: 2 for 1900-1999, 3 for 2000-2099. Other values are
        // not issued, so they are a Structure error.
        int century;
        switch (s.charAt(0)) {
            case '2' -> century = 1900;
            case '3' -> century = 2000;
            default -> {
                return ErrorKind.STRUCTURE;
            }
        }
        // Positions 1-6 are YYMMDD; combined with the century they must be a real date.
        if (!isCalendarDate(century + field(s.substring(1, 3)), field(s.substring(3, 5)), field(s.substring(5, 7)))) {
            return ErrorKind.DATE;
        }
        // Positions 7-8 are the governorate of birth, which must be in the table. The serial
        // (9-12) is free and the final digit is not checked because its algorithm is unpublished.
        int governorate = field(s.substring(7, 9));
        for (int code : GOVERNORATES) {
            if (code == governorate) {
                return null;
            }
        }
        return ErrorKind.STRUCTURE;
    }

    /** Separators removed; see {@link #compact(String)}. */
    private static String compactUnchecked(String value) {
        return stripSeparators(value);
    }

    // -----------------------------------------------------------------------------------------
    // Private helpers. Each identifier package carries its own copy of the helpers it uses, so
    // the packages share no code and have no dependencies.

    /** The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched. */
    private static String stripSeparators(String value) {
        StringBuilder out = new StringBuilder(value.length());
        for (int i = 0; i < value.length(); i++) {
            char c = value.charAt(i);
            if (c != ' ' && c != '.' && c != '-' && c != '/') {
                out.append(c);
            }
        }
        return out.toString();
    }

    /** True when {@code s} is non-empty and every character is an ASCII digit. */
    private static boolean isDigits(String s) {
        if (s.isEmpty()) {
            return false;
        }
        for (int i = 0; i < s.length(); i++) {
            char c = s.charAt(i);
            if (c < '0' || c > '9') {
                return false;
            }
        }
        return true;
    }

    /**
     * Every character a digit (else {@code CHARACTERS}), and one of the allowed lengths (else
     * {@code LENGTH}); {@code null} when both hold.
     */
    private static ErrorKind checkDigits(String s, int... lengths) {
        if (!isDigits(s)) {
            return ErrorKind.CHARACTERS;
        }
        for (int length : lengths) {
            if (s.length() == length) {
                return null;
            }
        }
        return ErrorKind.LENGTH;
    }

    /** The decimal value of an all-digit string; a value too large for a long saturates. */
    private static long number(String s) {
        long n = 0;
        for (int i = 0; i < s.length(); i++) {
            int d = (s.charAt(i) - '0') & 0xFFFF;
            n = n > (Long.MAX_VALUE - d) / 10 ? Long.MAX_VALUE : n * 10 + d;
        }
        return n;
    }

    /** The decimal value of a short all-digit field (a day, a month, a year). */
    private static int field(String s) {
        return (int) Math.min(number(s), Integer.MAX_VALUE);
    }

    /** True when year, month (1 to 12) and day name a real calendar day; the year is a full year. */
    private static boolean isCalendarDate(int year, int month, int day) {
        boolean leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
        int last = switch (month) {
            case 1, 3, 5, 7, 8, 10, 12 -> 31;
            case 4, 6, 9, 11 -> 30;
            case 2 -> leap ? 29 : 28;
            default -> 0;
        };
        return day >= 1 && day <= last;
    }
}
