import { describe, expect, test } from "vitest";

import { compact, ERROR_MESSAGES, IdentifierError, isValid, validate, MisrAlRaqmAlQawmi, type ValidationResult } from "../src/index.js";

/** Every worked example in spec/index.md, with its documented result. */
const WORKED: ReadonlyArray<readonly [string, ValidationResult]> = [
    ["29001011234567", { valid: true }],
    ["19001011234567", { valid: false, error: "Structure" }],
    ["29002301234567", { valid: false, error: "Date" }],
    ["29001019934567", { valid: false, error: "Structure" }],
    ["2900101123456", { valid: false, error: "Length" }],
    ["§9001011234567", { valid: false, error: "Characters" }],
];

describe("@publicprojects/misr-al-raqm-al-qawmi-with-typescript", () => {
    test("the documented example is valid, and every constructor agrees with validate", () => {
        expect(validate("29001011234567")).toEqual({ valid: true });
        expect(isValid("29001011234567")).toBe(true);
        const id = MisrAlRaqmAlQawmi.parse("29001011234567");
        expect(id.value).toBe(compact("29001011234567"));
        expect(id.value).toBe("29001011234567");
        expect(String(id)).toBe(id.value);
        expect(JSON.parse(JSON.stringify(id))).toBe(id.value);
        expect(MisrAlRaqmAlQawmi.tryParse("29001011234567")?.equals(id)).toBe(true);
        expect(id.equals(id)).toBe(true);
        expect(id.equals(MisrAlRaqmAlQawmi.parse(compact("29001011234567")))).toBe(true);
        expect(id.equals(null)).toBe(false);
        expect(id.equals(undefined)).toBe(false);
        expect(id.equals(id.value)).toBe(false);
        expect(id.equals({})).toBe(false);
    });

    test.each(WORKED)("worked example %j", (value, expected) => {
        expect(validate(value)).toEqual(expected);
        expect(isValid(value)).toBe(expected.valid);
        if (expected.valid) {
            expect(MisrAlRaqmAlQawmi.parse(value).value).toBe(compact(value));
        } else {
            expect(() => MisrAlRaqmAlQawmi.parse(value)).toThrow(IdentifierError);
            try {
                MisrAlRaqmAlQawmi.parse(value);
            } catch (error) {
                expect((error as IdentifierError).kind).toBe(expected.error);
            }
            expect(MisrAlRaqmAlQawmi.tryParse(value)).toBeUndefined();
        }
    });

    test("compact is idempotent, and validating a value or its compact form agrees", () => {
        for (const [value] of WORKED) {
            const once = compact(value);
            expect(compact(once)).toBe(once);
            expect(validate(once)).toEqual(validate(value));
        }
    });

    test("validation is total: no string throws", () => {
        const example = [..."29001011234567"];
        for (let i = 0; i < example.length; i++) {
            for (const replacement of ["é", "€", "𝟘", "\u0000", "a", "Z", "-", " "]) {
                const chars = [...example];
                chars[i] = replacement;
                expect(() => validate(chars.join(""))).not.toThrow();
                expect(() => compact(chars.join(""))).not.toThrow();
            }
        }
        for (let i = 0; i + 1 < example.length; i++) {
            for (const replacement of ["é", "ß", "Ñ"]) {
                const chars = [...example];
                chars.splice(i, 2, replacement);
                expect(() => validate(chars.join(""))).not.toThrow();
            }
        }
        for (let n = 0; n < 40; n++) {
            for (const c of ["0", "9", "A", "é", "€", "§"]) {
                expect(() => validate(c.repeat(n))).not.toThrow();
            }
        }
        expect(() => validate("\ud800" + "29001011234567")).not.toThrow();
    });

    test("errors name the rule and never echo the input", () => {
        const result = validate("§9001011234567");
        expect(result).toEqual({ valid: false, error: "Characters" });
        expect(() => MisrAlRaqmAlQawmi.parse("§9001011234567")).toThrow(IdentifierError);
        try {
            MisrAlRaqmAlQawmi.parse("§9001011234567");
        } catch (error) {
            expect(error).toBeInstanceOf(IdentifierError);
            expect((error as IdentifierError).kind).toBe("Characters");
            expect((error as IdentifierError).message).toBe(ERROR_MESSAGES.Characters);
            expect((error as IdentifierError).message).not.toContain("§");
        }
        expect(MisrAlRaqmAlQawmi.tryParse("§9001011234567")).toBeUndefined();
        expect(ERROR_MESSAGES.Checksum).toBe("the check digit or check letter does not match");
        expect(Object.isFrozen(ERROR_MESSAGES)).toBe(true);
    });

    test("a value that is not a string is a programming error", () => {
        expect(() => validate(42 as unknown as string)).toThrow(/^validate:/);
        expect(() => isValid(42 as unknown as string)).toThrow(/^isValid:/);
        expect(() => compact(null as unknown as string)).toThrow(/^compact:/);
        expect(() => MisrAlRaqmAlQawmi.parse(undefined as unknown as string)).toThrow(/^MisrAlRaqmAlQawmi\.parse:/);
        expect(() => MisrAlRaqmAlQawmi.tryParse(undefined as unknown as string)).toThrow(/^MisrAlRaqmAlQawmi\.tryParse:/);
    });
});

describe("@publicprojects/misr-al-raqm-al-qawmi-with-typescript: scheme-specific cases", () => {
    test("checks century date and governorate", () => {
        // Century digit 1 is not issued.
        expect(validate("19001011234567")).toEqual({ valid: false, error: "Structure" });
        // 30 February 1990 is not a real date.
        expect(validate("29002301234567")).toEqual({ valid: false, error: "Date" });
        // Governorate 99 does not exist.
        expect(validate("29001019934567")).toEqual({ valid: false, error: "Structure" });
    });

    test("covers worked cases", () => {
        expect(validate("2900101123456")).toEqual({ valid: false, error: "Length" });
    });
});
