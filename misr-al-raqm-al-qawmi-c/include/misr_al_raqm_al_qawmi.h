/**
 * @file misr_al_raqm_al_qawmi.h
 * @brief Validate the National Number of Egypt (الرقم القومي (Al-Raqm Al-Qawmi)).
 *
 * Fourteen digits. The first digit encodes century of birth (2 for 1900-1999, 3 for 2000-2099); the
 * next six encode date of birth (YYMMDD); the next two encode governorate of birth/registration;
 * the next four are a serial number whose own parity encodes sex (odd male, even female); the
 * fourteenth digit is a check digit.
 *
 * Fourteen digits: a century digit (2 for the 1900s, 3 for the 2000s), YYMMDD, a two-digit
 * governorate code, a four-digit serial and a final digit. The check-digit algorithm is not
 * published, so the century, the date and the governorate are checked.
 *
 * The rules are tried in order and the first one broken is reported:
 *
 * - MISR_AL_RAQM_AL_QAWMI_CHARACTERS: a character outside the identifier's alphabet, such as a
 *   letter where only digits belong, a lower-case letter, or a symbol.
 * - MISR_AL_RAQM_AL_QAWMI_LENGTH: too few or too many characters once separators are removed.
 * - MISR_AL_RAQM_AL_QAWMI_STRUCTURE: a rule of the scheme is broken, such as an unassigned prefix,
 *   a reserved block, a region code that does not exist, or a serial that is never issued.
 * - MISR_AL_RAQM_AL_QAWMI_DATE: the embedded date of birth is not a real calendar date.
 *
 * Nothing is repaired: a value is never trimmed to length, padded, re-cased or guessed. A value
 * that passes is well formed; it does not prove that the identifier was issued.
 *
 * Strings are NUL-terminated and read as bytes (UTF-8), exactly as the Rust crate reads its
 * &str. Every function is total: it returns for any string of any length and any bytes, never
 * reads or writes out of bounds, and keeps no state, so it is safe to call from any thread.
 *
 * This library is the C twin of the Rust crate misr-al-raqm-al-qawmi: same rules, same error kinds,
 * same worked examples. The contract is in spec/index.md.
 */
#ifndef MISR_AL_RAQM_AL_QAWMI_H
#define MISR_AL_RAQM_AL_QAWMI_H

#include <stdbool.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * The result of validation: MISR_AL_RAQM_AL_QAWMI_OK, or why the identifier failed (which rule it
 * broke).
 *
 * The error kinds are the same in every identifier library of this family, and match the Rust
 * crates' Error variants. Describe one with misr_al_raqm_al_qawmi_describe(); the description never
 * contains any part of the input, so it is safe to log.
 */
typedef enum misr_al_raqm_al_qawmi_result {
    /** Every rule passes: the value is well formed. */
    MISR_AL_RAQM_AL_QAWMI_OK = 0,
    /**
     * Characters: Characters that cannot appear in this identifier. For this identifier: a
     * character outside the identifier's alphabet, such as a letter where only digits belong, a
     * lower-case letter, or a symbol.
     */
    MISR_AL_RAQM_AL_QAWMI_CHARACTERS = 1,
    /**
     * Length: The wrong number of characters. For this identifier: too few or too many characters
     * once separators are removed.
     */
    MISR_AL_RAQM_AL_QAWMI_LENGTH = 2,
    /**
     * Checksum: The check digit or check letter does not match. Never reported by this identifier;
     * it exists so that every identifier package has the same error kinds.
     */
    MISR_AL_RAQM_AL_QAWMI_CHECKSUM = 3,
    /**
     * Date: An embedded date of birth that is not a real calendar date. For this identifier: the
     * embedded date of birth is not a real calendar date.
     */
    MISR_AL_RAQM_AL_QAWMI_DATE = 4,
    /**
     * Structure: Another structural rule of the scheme (an unassigned prefix, a reserved block, an
     * impossible serial). For this identifier: a rule of the scheme is broken, such as an
     * unassigned prefix, a reserved block, a region code that does not exist, or a serial that is
     * never issued.
     */
    MISR_AL_RAQM_AL_QAWMI_STRUCTURE = 5,
} misr_al_raqm_al_qawmi_result;

/**
 * The size of misr_al_raqm_al_qawmi_value::compact: longer than the compact form of any valid
 * value.
 */
#define MISR_AL_RAQM_AL_QAWMI_VALUE_CAPACITY 64

/**
 * A National Number (Egypt) that has passed misr_al_raqm_al_qawmi_validate(), held in its compact
 * form. Make one with misr_al_raqm_al_qawmi_parse(); two spellings of one identifier give equal
 * compact strings (compare them with strcmp).
 */
typedef struct misr_al_raqm_al_qawmi_value {
    /** The compact form, NUL-terminated. */
    char compact[MISR_AL_RAQM_AL_QAWMI_VALUE_CAPACITY];
} misr_al_raqm_al_qawmi_value;

/**
 * Validates a National Number (Egypt). The value is first reduced to its compact form (see
 * misr_al_raqm_al_qawmi_compact()); the rules then run in order and the first one broken is
 * returned. A passing value is well formed; it is not proof that the identifier was issued.
 *
 * @param value A NUL-terminated string, read as UTF-8 bytes. NULL is rejected as
 *              MISR_AL_RAQM_AL_QAWMI_CHARACTERS.
 * @return MISR_AL_RAQM_AL_QAWMI_OK when every rule passes, otherwise the kind of the first rule
 *     broken.
 */
misr_al_raqm_al_qawmi_result misr_al_raqm_al_qawmi_validate(const char *value);

/**
 * True when misr_al_raqm_al_qawmi_validate() returns MISR_AL_RAQM_AL_QAWMI_OK.
 *
 * @param value A NUL-terminated string, or NULL (which is not valid).
 */
bool misr_al_raqm_al_qawmi_is_valid(const char *value);

/**
 * As misr_al_raqm_al_qawmi_validate(), for a string given by its bytes and length rather than
 * NUL-terminated, so
 * it may contain NUL bytes (which no identifier allows).
 *
 * @param value  The bytes of the string; NULL is rejected as MISR_AL_RAQM_AL_QAWMI_CHARACTERS.
 * @param length The number of bytes.
 */
misr_al_raqm_al_qawmi_result misr_al_raqm_al_qawmi_validate_n(const char *value, size_t length);

/**
 * True when misr_al_raqm_al_qawmi_validate_n() returns MISR_AL_RAQM_AL_QAWMI_OK.
 *
 * @param value  The bytes of the string, or NULL (which is not valid).
 * @param length The number of bytes.
 */
bool misr_al_raqm_al_qawmi_is_valid_n(const char *value, size_t length);

/**
 * Writes the form that is validated and stored. The identifier with its separators (space, dot,
 * dash, slash) removed; nothing else is touched. It never fails: validation, not normalization,
 * decides whether a value is acceptable. Applying it twice gives the same result as applying it
 * once.
 *
 * It behaves like snprintf: it returns the length of the whole compact form (without the NUL)
 * and, when out_size is not zero, writes as much of it as fits in out_size - 1 bytes followed by
 * a NUL. The result was cut short exactly when the return value is out_size or more; a cut may
 * fall inside a multi-byte character. Nothing is written when out_size is zero.
 *
 * @param value    A NUL-terminated string; NULL compacts to the empty string.
 * @param out      The buffer to write to; may be NULL (nothing is written).
 * @param out_size The size of out in bytes.
 * @return The length of the compact form, which may be more than out_size - 1.
 */
size_t misr_al_raqm_al_qawmi_compact(const char *value, char *out, size_t out_size);

/**
 * As misr_al_raqm_al_qawmi_compact(), for a string given by its bytes and length rather than
 * NUL-terminated. A NUL
 * byte in the value is kept in the compact form like any other non-separator byte, so use the
 * returned length rather than strlen on the result.
 *
 * @param value    The bytes of the string; NULL compacts to the empty string.
 * @param length   The number of bytes.
 * @param out      The buffer to write to; may be NULL (nothing is written).
 * @param out_size The size of out in bytes.
 * @return The length of the compact form, which may be more than out_size - 1.
 */
size_t misr_al_raqm_al_qawmi_compact_n(const char *value, size_t length, char *out, size_t out_size);

/**
 * Validates the value as misr_al_raqm_al_qawmi_validate() does and, when it is valid, keeps its
 * compact form.
 *
 * @param value A NUL-terminated string, or NULL (rejected as MISR_AL_RAQM_AL_QAWMI_CHARACTERS).
 * @param out   Receives the compact form when the result is MISR_AL_RAQM_AL_QAWMI_OK, and the empty
 *              string
 *              otherwise; NULL is rejected as MISR_AL_RAQM_AL_QAWMI_CHARACTERS.
 * @return The same result as misr_al_raqm_al_qawmi_validate().
 */
misr_al_raqm_al_qawmi_result misr_al_raqm_al_qawmi_parse(const char *value, misr_al_raqm_al_qawmi_value *out);

/**
 * A short lower-case description of a result, the same text as the Rust crate's Display for
 * the matching Error (and "valid" for MISR_AL_RAQM_AL_QAWMI_OK). It never contains any part of the
 * input.
 *
 * @param result A misr_al_raqm_al_qawmi_result value.
 * @return A static string; "unknown result" for a value outside the enum.
 */
const char *misr_al_raqm_al_qawmi_describe(misr_al_raqm_al_qawmi_result result);

#ifdef __cplusplus
}
#endif

#endif /* MISR_AL_RAQM_AL_QAWMI_H */
