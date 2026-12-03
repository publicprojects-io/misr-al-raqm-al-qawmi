/*
 * misr_al_raqm_al_qawmi.c: the National Number (Egypt) validator.
 *
 * The C twin of the Rust crate misr-al-raqm-al-qawmi; the public API is documented in
 * include/misr_al_raqm_al_qawmi.h and
 * the contract in spec/index.md. Every helper here is static: the only visible symbols are the
 * misr_al_raqm_al_qawmi_ functions declared in the header.
 */
#include "misr_al_raqm_al_qawmi.h"

#include <stdint.h>
#include <stdlib.h>
#include <string.h>

/* The size of the stack buffer validation compacts into. A longer compact form (far longer
 * than any identifier) is built on the heap, so that the answer is the Rust crate's for every
 * input, however long. */
#define COMPACT_STACK_BUFFER 256

/* ---------------------------------------------------------------------------------------------
 * Private helpers. Each identifier library carries its own copy of the helpers it uses, so the
 * libraries share no code and have no dependencies. */

/* Writes byte c at position at of a compact form being built in out (out_size bytes), when it
 * fits with room left for the terminating NUL; otherwise does nothing. Every compact function
 * writes through emit, so a short buffer is never overrun, and returns the full length. */
static void emit(char *out, size_t out_size, size_t at, char c) {
    if (out != NULL && at + 1 < out_size) {
        out[at] = c;
    }
}

/* The identifier (length bytes) with its separators (space, dot, dash, slash) removed; nothing
 * else is touched. Writes what fits into out (see emit) and returns the full length. */
static size_t strip_separators(const char *value, size_t length, char *out, size_t out_size) {
    size_t len = 0;
    for (size_t i = 0; i < length; i++) {
        char c = value[i];
        if (c != ' ' && c != '.' && c != '-' && c != '/') {
            emit(out, out_size, len++, c);
        }
    }
    return len;
}

/* True when byte c is an ASCII digit. */
static bool is_digit(char c) {
    return c >= '0' && c <= '9';
}

/* True when s (n bytes) is non-empty and every byte is an ASCII digit. */
static bool is_digits(const char *s, size_t n) {
    if (n == 0) {
        return false;
    }
    for (size_t i = 0; i < n; i++) {
        if (!is_digit(s[i])) {
            return false;
        }
    }
    return true;
}

/* Every byte a digit (else Characters), and the length one of the count allowed lengths (else
 * Length); MISR_AL_RAQM_AL_QAWMI_OK when both hold. */
static misr_al_raqm_al_qawmi_result check_digits(const char *s, size_t n, const size_t *lengths, size_t count) {
    if (!is_digits(s, n)) {
        return MISR_AL_RAQM_AL_QAWMI_CHARACTERS;
    }
    for (size_t i = 0; i < count; i++) {
        if (lengths[i] == n) {
            return MISR_AL_RAQM_AL_QAWMI_OK;
        }
    }
    return MISR_AL_RAQM_AL_QAWMI_LENGTH;
}

/* The decimal value of an all-digit string s (n bytes); long input saturates. */
static uint64_t number(const char *s, size_t n) {
    uint64_t value = 0;
    for (size_t i = 0; i < n; i++) {
        uint64_t d = (uint64_t)(unsigned char)((unsigned char)s[i] - '0');
        if (value > (UINT64_MAX - d) / 10) {
            value = UINT64_MAX;
        } else {
            value = value * 10 + d;
        }
    }
    return value;
}

/* The decimal value of a short all-digit field (a day, a month, a year); saturates at
 * UINT32_MAX. */
static uint32_t field(const char *s, size_t n) {
    uint64_t value = number(s, n);
    return value > UINT32_MAX ? UINT32_MAX : (uint32_t)value;
}

/* True when year, month (1 to 12) and day name a real calendar day; the year is a full year. */
static bool is_calendar_date(uint32_t year, uint32_t month, uint32_t day) {
    bool leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    uint32_t last;
    switch (month) {
    case 1: case 3: case 5: case 7: case 8: case 10: case 12:
        last = 31;
        break;
    case 4: case 6: case 9: case 11:
        last = 30;
        break;
    case 2:
        last = leap ? 29 : 28;
        break;
    default:
        return false;
    }
    return day >= 1 && day <= last;
}

/* ---------------------------------------------------------------------------------------------
 * The compact form, built into a caller's buffer. */

static size_t compact_unchecked(const char *value, size_t length, char *out, size_t out_size);

/* The compact form of value (length bytes) as a NUL-terminated string of *len bytes: in buf
 * (buf_size bytes) when it fits, otherwise in a new heap block that the caller frees. NULL only
 * when that heap allocation fails. */
static char *compact_view(const char *value, size_t length, char *buf, size_t buf_size, size_t *len) {
    size_t n = compact_unchecked(value, length, buf, buf_size);
    *len = n;
    if (n < buf_size) {
        buf[n] = '\0';
        return buf;
    }
    char *heap = malloc(n + 1);
    if (heap == NULL) {
        return NULL;
    }
    (void)compact_unchecked(value, length, heap, n + 1);
    heap[n] = '\0';
    return heap;
}

/* ---------------------------------------------------------------------------------------------
 * The validator. It receives the compact form (s, n bytes; s[n] is NUL) and applies the
 * scheme's rules in order, returning the first rule broken, or MISR_AL_RAQM_AL_QAWMI_OK when every
 * rule passes. It
 * returns exactly what the Rust crate's validator returns for the same input. */

static misr_al_raqm_al_qawmi_result validate_compact(const char *s, size_t n) {
    // Governorate codes used in the national ID: 01-04 are the urban governorates (Cairo,
    // Alexandria, Port Said, Suez), 11-19 Lower Egypt, 21-29 Upper Egypt, 31-35 the frontier
    // governorates, and 88 for people born abroad.
    static const uint32_t GOVERNORATES[28] = {
        1, 2, 3, 4, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 25, 26, 27, 28, 29, 31, 32,
        33, 34, 35, 88,
    };
    // Digits only (else Characters), fourteen of them (else Length).
    misr_al_raqm_al_qawmi_result r = check_digits(s, n, (const size_t[]){14}, 1);
    if (r != MISR_AL_RAQM_AL_QAWMI_OK) {
        return r;
    }
    // Position 0 is the century of birth: 2 for 1900-1999, 3 for 2000-2099. Other values are
    // not issued, so they are a Structure error.
    uint32_t century;
    if (s[0] == '2') {
        century = 1900;
    } else if (s[0] == '3') {
        century = 2000;
    } else {
        return MISR_AL_RAQM_AL_QAWMI_STRUCTURE;
    }
    // Positions 1-6 are YYMMDD; combined with the century they must be a real date.
    if (!is_calendar_date(century + field(s + 1, 2), field(s + 3, 2), field(s + 5, 2))) {
        return MISR_AL_RAQM_AL_QAWMI_DATE;
    }
    // Positions 7-8 are the governorate of birth, which must be in the table. The serial
    // (9-12) is free and the final digit is not checked because its algorithm is unpublished.
    uint32_t governorate = field(s + 7, 2);
    for (size_t i = 0; i < 28; i++) {
        if (GOVERNORATES[i] == governorate) {
            return MISR_AL_RAQM_AL_QAWMI_OK;
        }
    }
    return MISR_AL_RAQM_AL_QAWMI_STRUCTURE;
}

/* Removes separators; see the public compact function. */
static size_t compact_unchecked(const char *value, size_t length, char *out, size_t out_size) {
    return strip_separators(value, length, out, out_size);
}

/* ---------------------------------------------------------------------------------------------
 * The public API. */

misr_al_raqm_al_qawmi_result misr_al_raqm_al_qawmi_validate(const char *value) {
    if (value == NULL) {
        return MISR_AL_RAQM_AL_QAWMI_CHARACTERS;
    }
    return misr_al_raqm_al_qawmi_validate_n(value, strlen(value));
}

misr_al_raqm_al_qawmi_result misr_al_raqm_al_qawmi_validate_n(const char *value, size_t length) {
    if (value == NULL) {
        return MISR_AL_RAQM_AL_QAWMI_CHARACTERS;
    }
    /* Separators are removed first, then the identifier's own rules run on what remains. */
    char buf[COMPACT_STACK_BUFFER];
    size_t n;
    char *s = compact_view(value, length, buf, sizeof buf, &n);
    if (s == NULL) {
        /* Only a compact form of COMPACT_STACK_BUFFER bytes or more reaches the heap, and no
         * identifier is that long. */
        return MISR_AL_RAQM_AL_QAWMI_LENGTH;
    }
    misr_al_raqm_al_qawmi_result result = validate_compact(s, n);
    if (s != buf) {
        free(s);
    }
    return result;
}

bool misr_al_raqm_al_qawmi_is_valid(const char *value) {
    return misr_al_raqm_al_qawmi_validate(value) == MISR_AL_RAQM_AL_QAWMI_OK;
}

bool misr_al_raqm_al_qawmi_is_valid_n(const char *value, size_t length) {
    return misr_al_raqm_al_qawmi_validate_n(value, length) == MISR_AL_RAQM_AL_QAWMI_OK;
}

size_t misr_al_raqm_al_qawmi_compact(const char *value, char *out, size_t out_size) {
    return misr_al_raqm_al_qawmi_compact_n(value, value == NULL ? 0 : strlen(value), out, out_size);
}

size_t misr_al_raqm_al_qawmi_compact_n(const char *value, size_t length, char *out, size_t out_size) {
    if (out == NULL) {
        out_size = 0;
    }
    size_t n = value == NULL ? 0 : compact_unchecked(value, length, out, out_size);
    if (out_size > 0) {
        out[n < out_size ? n : out_size - 1] = '\0';
    }
    return n;
}

misr_al_raqm_al_qawmi_result misr_al_raqm_al_qawmi_parse(const char *value, misr_al_raqm_al_qawmi_value *out) {
    if (out == NULL) {
        return MISR_AL_RAQM_AL_QAWMI_CHARACTERS;
    }
    out->compact[0] = '\0';
    misr_al_raqm_al_qawmi_result result = misr_al_raqm_al_qawmi_validate(value);
    if (result != MISR_AL_RAQM_AL_QAWMI_OK) {
        return result;
    }
    if (misr_al_raqm_al_qawmi_compact(value, out->compact, sizeof out->compact) >= sizeof out->compact) {
        /* Unreachable: no valid compact form is that long. */
        out->compact[0] = '\0';
        return MISR_AL_RAQM_AL_QAWMI_LENGTH;
    }
    return MISR_AL_RAQM_AL_QAWMI_OK;
}

const char *misr_al_raqm_al_qawmi_describe(misr_al_raqm_al_qawmi_result result) {
    switch (result) {
    case MISR_AL_RAQM_AL_QAWMI_OK:
        return "valid";
    case MISR_AL_RAQM_AL_QAWMI_CHARACTERS:
        return "characters that cannot appear in this identifier";
    case MISR_AL_RAQM_AL_QAWMI_LENGTH:
        return "the wrong number of characters";
    case MISR_AL_RAQM_AL_QAWMI_CHECKSUM:
        return "the check digit or check letter does not match";
    case MISR_AL_RAQM_AL_QAWMI_DATE:
        return "an embedded date that is not a real calendar date";
    case MISR_AL_RAQM_AL_QAWMI_STRUCTURE:
        return "a structural rule of the scheme is broken";
    }
    return "unknown result";
}
