import Foundation
import XCTest
import PublicProjectsMisrAlRaqmAlQawmi

final class MisrAlRaqmAlQawmiTests: XCTestCase {
    /// Every worked example in spec/index.md, with its documented result (nil when valid).
    let worked: [(String, ErrorKind?)] = [
        ("29001011234567", nil),
        ("19001011234567", .structure),
        ("29002301234567", .date),
        ("29001019934567", .structure),
        ("2900101123456", .length),
        ("§9001011234567", .characters),
    ]

    /// Asserts the result of `validate` for one value; nil means valid.
    func expect(_ value: String, _ want: ErrorKind?, file: StaticString = #filePath, line: UInt = #line) {
        XCTAssertEqual(MisrAlRaqmAlQawmi.validate(value), want, "validate(\(value.debugDescription))", file: file, line: line)
    }

    /// Asserts that two strings have the same UTF-8 bytes (String == would allow canonical
    /// equivalents).
    func sameBytes(_ a: String, _ b: String, file: StaticString = #filePath, line: UInt = #line) {
        XCTAssertEqual(Array(a.utf8), Array(b.utf8), "\(a.debugDescription) != \(b.debugDescription)", file: file, line: line)
    }

    func testExampleIsValidAndEveryConstructorAgrees() throws {
        expect("29001011234567", nil)
        XCTAssertTrue(MisrAlRaqmAlQawmi.isValid("29001011234567"))
        let id = try MisrAlRaqmAlQawmi.parse("29001011234567")
        sameBytes(id.value, MisrAlRaqmAlQawmi.compact("29001011234567"))
        sameBytes(id.value, "29001011234567")
        sameBytes(id.description, id.value)
        XCTAssertEqual(MisrAlRaqmAlQawmi("29001011234567"), id)
        XCTAssertEqual(MisrAlRaqmAlQawmi(id.description), id)
        XCTAssertEqual(try MisrAlRaqmAlQawmi.parse(MisrAlRaqmAlQawmi.compact("29001011234567")), id, "two spellings of one identifier differ")
        XCTAssertEqual(Set([id, try MisrAlRaqmAlQawmi.parse(MisrAlRaqmAlQawmi.compact("29001011234567"))]).count, 1)
        XCTAssertFalse(id < id)
        let data = try JSONEncoder().encode([id])
        let encoder = JSONEncoder()
        encoder.outputFormatting = .withoutEscapingSlashes
        XCTAssertEqual(String(decoding: try encoder.encode([id]), as: UTF8.self), "[\"29001011234567\"]")
        XCTAssertEqual(try JSONDecoder().decode([MisrAlRaqmAlQawmi].self, from: data), [id])
        XCTAssertThrowsError(try JSONDecoder().decode([MisrAlRaqmAlQawmi].self, from: Data("[\"§9001011234567\"]".utf8)))
    }

    func testWorkedExamples() {
        for (value, want) in worked {
            expect(value, want)
            XCTAssertEqual(MisrAlRaqmAlQawmi.isValid(value), want == nil, "isValid(\(value.debugDescription)) disagrees with validate")
            XCTAssertEqual(MisrAlRaqmAlQawmi(value) == nil, want != nil)
            do {
                let id = try MisrAlRaqmAlQawmi.parse(value)
                XCTAssertNil(want, "parse(\(value.debugDescription)) accepted")
                sameBytes(id.value, MisrAlRaqmAlQawmi.compact(value))
            } catch {
                XCTAssertEqual(error as? ErrorKind, want, "parse(\(value.debugDescription)) threw \(error)")
            }
        }
    }

    func testCompactIsIdempotent() {
        for (value, want) in worked {
            let once = MisrAlRaqmAlQawmi.compact(value)
            sameBytes(MisrAlRaqmAlQawmi.compact(once), once)
            expect(once, want)
        }
    }

    func testValidationIsTotal() {
        let scalars = Array("29001011234567".unicodeScalars)
        let replacements: [Unicode.Scalar] = ["é", "€", "𝟘", "\u{0}", "a", "Z", "-", " ", "\u{301}"]
        for i in scalars.indices {
            for r in replacements {
                var copied = scalars
                copied[i] = r
                let value = String(String.UnicodeScalarView(copied))
                _ = MisrAlRaqmAlQawmi.validate(value)
                _ = MisrAlRaqmAlQawmi.compact(value)
                _ = MisrAlRaqmAlQawmi(value)
            }
        }
        for i in 0..<max(scalars.count - 1, 0) {
            for r in ["é", "ß", "Ñ", "𝟘", "e\u{301}", "🇬🇧"] {
                let value = String(String.UnicodeScalarView(scalars[..<i])) + r + String(String.UnicodeScalarView(scalars[(i + 2)...]))
                _ = MisrAlRaqmAlQawmi.validate(value)
            }
        }
        for n in 0..<40 {
            for c in ["0", "9", "A", "é", "€", "§"] {
                _ = MisrAlRaqmAlQawmi.validate(String(repeating: c, count: n))
            }
        }
        // Swift strings are always valid Unicode; decoding invalid UTF-8 gives U+FFFD.
        _ = MisrAlRaqmAlQawmi.validate(String(decoding: [0xFF, 0xFE], as: UTF8.self))
    }

    func testErrorsNameTheRuleAndNeverEchoTheInput() {
        let error = MisrAlRaqmAlQawmi.validate("§9001011234567")
        XCTAssertEqual(error, .characters)
        XCTAssertEqual(error?.description, "characters that cannot appear in this identifier")
        XCTAssertFalse(String(describing: error).contains("§"))
        XCTAssertEqual(ErrorKind.checksum.description, "the check digit or check letter does not match")
        XCTAssertEqual(ErrorKind.allCases.map(\.rawValue), ["Characters", "Length", "Checksum", "Date", "Structure"])
    }

    // Scheme-specific cases, ported from the Rust crate's tests.

    func testChecksCenturyDateAndGovernorate() {
        // Century digit 1 is not issued.
        expect("19001011234567", .structure)
        // 30 February 1990 is not a real date.
        expect("29002301234567", .date)
        // Governorate 99 does not exist.
        expect("29001019934567", .structure)
    }

    func testCoversWorkedCases() {
        expect("2900101123456", .length)
    }
}
