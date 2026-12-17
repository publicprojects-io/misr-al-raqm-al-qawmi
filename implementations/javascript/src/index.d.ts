/**
 * # National Number — Egypt
 *
 * Validate the National Number of Egypt (الرقم القومي (Al-Raqm Al-Qawmi)).
 *
 * Fourteen digits. The first digit encodes century of birth (2 for 1900-1999, 3 for 2000-2099); the
 * next six encode date of birth (YYMMDD); the next two encode governorate of birth/registration;
 * the next four are a serial number whose own parity encodes sex (odd male, even female); the
 * fourteenth digit is a check digit.
 *
 * **Where to find it:** Printed on the Egyptian National Identity Card (بطاقة الرقم القومي) issued
 * by Egypt's Civil Status Organization, and required for both public and private health-insurance
 * and healthcare-facility registration.
 *
 * | | |
 * |---|---|
 * | Country | Egypt (مصر (Miṣr)), ISO 3166 code `EG` |
 * | Identifier | National Number |
 * | Native name | الرقم القومي (Al-Raqm Al-Qawmi) |
 * | Check digit | none published; format rules only |
 *
 * ## Format
 *
 * Fourteen digits. The first digit encodes century of birth (2 for 1900-1999, 3 for 2000-2099); the
 * next six encode date of birth (YYMMDD); the next two encode governorate of birth/registration;
 * the next four are a serial number whose own parity encodes sex (odd male, even female); the
 * fourteenth digit is a check digit.
 *
 * ## Validation rules
 *
 * Fourteen digits: a century digit (2 for the 1900s, 3 for the 2000s), YYMMDD, a two-digit
 * governorate code, a four-digit serial and a final digit. The check-digit algorithm is not
 * published, so the century, the date and the governorate are checked.
 *
 * The rules are tried in order and the first one broken is reported:
 *
 * - `"Characters"`: a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol.
 * - `"Length"`: too few or too many characters once separators are removed.
 * - `"Structure"`: a rule of the scheme is broken, such as an unassigned prefix, a reserved block, a region code that does not exist, or a serial that is never issued.
 * - `"Date"`: the embedded date of birth is not a real calendar date.
 *
 * Nothing is repaired: a value is never trimmed to length, padded, re-cased or guessed. A value
 * that passes is well formed; it does not prove that the identifier was issued.
 *
 * ## Example
 *
 * ```js
 * import { validate, MisrAlRaqmAlQawmi } from "@publicprojects/misr-al-raqm-al-qawmi-with-javascript";
 *
 * validate("29001011234567"); // { valid: true }
 * MisrAlRaqmAlQawmi.parse("29001011234567").value; // "29001011234567"
 * ```
 *
 * This package is the JavaScript twin of the Rust crate `misr-al-raqm-al-qawmi`: same rules, same
 * error
 * kinds, same worked examples. The contract is in `spec/index.md`.
 *
 * @packageDocumentation
 */

/**
 * The rule an identifier broke. The kinds are the same in every identifier package of this
 * family, and match the Rust crates' `Error` variants.
 */
export type ErrorKind = "Characters" | "Length" | "Checksum" | "Date" | "Structure";

/** The result of {@link validate}: valid, or invalid with the first rule broken. */
export type ValidationResult =
    | { readonly valid: true }
    | { readonly valid: false; readonly error: ErrorKind };

/**
 * A short lower-case description of each {@link ErrorKind}, the same text as the Rust crate's
 * `Display`. It never contains any part of the input.
 */
export declare const ERROR_MESSAGES: {
    readonly Characters: "characters that cannot appear in this identifier";
    readonly Length: "the wrong number of characters";
    readonly Checksum: "the check digit or check letter does not match";
    readonly Date: "an embedded date that is not a real calendar date";
    readonly Structure: "a structural rule of the scheme is broken";
};

/**
 * Thrown by {@link MisrAlRaqmAlQawmi.parse} for a value that {@link validate} rejects. Its `kind` names
 * the rule broken and its `message` is {@link ERROR_MESSAGES}`[kind]`; neither contains any
 * part of the input, so it is safe to log.
 */
export declare class IdentifierError extends Error {
    /** The rule the value broke. */
    readonly kind: ErrorKind;
    /** @param kind - The rule the value broke. */
    constructor(kind: ErrorKind);
}

/**
 * Validates a National Number (Egypt): `{ valid: true }`, or
 * `{ valid: false, error }` naming the first rule broken.
 *
 * @param value - The identifier as typed or stored, with or without separators.
 * @throws TypeError when `value` is not a string.
 *
 * @example
 * ```ts
 * validate("29001011234567"); // { valid: true }
 * validate("§9001011234567"); // { valid: false, error: "Characters" }
 * ```
 */
export declare function validate(value: string): ValidationResult;

/**
 * True when {@link validate} accepts the identifier.
 *
 * @param value - The identifier as typed or stored.
 * @throws TypeError when `value` is not a string.
 */
export declare function isValid(value: string): boolean;

/**
 * The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched.
 *
 * @param value - The identifier as typed or stored.
 * @throws TypeError when `value` is not a string.
 *
 * @example
 * ```ts
 * compact("29001011234567"); // "29001011234567"
 * ```
 */
export declare function compact(value: string): string;

/**
 * A National Number (Egypt) that has passed {@link validate}, held in its
 * {@link compact} form. Make one with {@link MisrAlRaqmAlQawmi.parse} or {@link MisrAlRaqmAlQawmi.tryParse}.
 */
export declare class MisrAlRaqmAlQawmi {
    #private;
    private constructor();
    /**
     * Validates the identifier and keeps its {@link compact} form.
     *
     * @throws {@link IdentifierError} naming the first rule broken.
     * @throws TypeError when `value` is not a string.
     */
    static parse(value: string): MisrAlRaqmAlQawmi;
    /**
     * Like {@link MisrAlRaqmAlQawmi.parse}, but returns `undefined` instead of throwing for an
     * invalid value.
     *
     * @throws TypeError when `value` is not a string.
     */
    static tryParse(value: string): MisrAlRaqmAlQawmi | undefined;
    /** The identifier in its {@link compact} form. */
    get value(): string;
    /** True when both hold the same identifier (compared in {@link compact} form). */
    equals(other: unknown): boolean;
    /** The {@link compact} form, without separators. */
    toString(): string;
    /** The {@link compact} form, so `JSON.stringify` writes the identifier as a string. */
    toJSON(): string;
}
