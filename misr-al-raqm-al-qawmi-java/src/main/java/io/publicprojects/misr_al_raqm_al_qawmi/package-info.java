/**
 * Validate the National Number of Egypt (الرقم القومي (Al-Raqm Al-Qawmi)).
 *
 * <p>Fourteen digits. The first digit encodes century of birth (2 for 1900-1999, 3 for 2000-2099); the
 * next six encode date of birth (YYMMDD); the next two encode governorate of birth/registration;
 * the next four are a serial number whose own parity encodes sex (odd male, even female); the
 * fourteenth digit is a check digit.
 *
 * <p>Fourteen digits: a century digit (2 for the 1900s, 3 for the 2000s), YYMMDD, a two-digit
 * governorate code, a four-digit serial and a final digit. The check-digit algorithm is not
 * published, so the century, the date and the governorate are checked.
 *
 * <p>The rules are tried in order and the first one broken is reported:
 *
 * <ul>
 *   <li>{@link ErrorKind#CHARACTERS}: a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol.</li>
 *   <li>{@link ErrorKind#LENGTH}: too few or too many characters once separators are removed.</li>
 *   <li>{@link ErrorKind#STRUCTURE}: a rule of the scheme is broken, such as an unassigned prefix, a reserved block, a region code that does not exist, or a serial that is never issued.</li>
 *   <li>{@link ErrorKind#DATE}: the embedded date of birth is not a real calendar date.</li>
 * </ul>
 *
 * <p>Nothing is repaired: a value is never trimmed to length, padded, re-cased or guessed. A
 * value that passes is well formed; it does not prove that the identifier was issued.
 *
 * <p>This package is the Java twin of the Rust crate {@code misr-al-raqm-al-qawmi}: same rules, same error
 * kinds, same worked examples. The contract is in {@code spec/index.md}.
 */
package io.publicprojects.misr_al_raqm_al_qawmi;
