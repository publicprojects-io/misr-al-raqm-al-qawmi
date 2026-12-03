<?php

declare(strict_types=1);

namespace PublicProjects\MisrAlRaqmAlQawmi\Tests;

use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;
use PublicProjects\MisrAlRaqmAlQawmi\ErrorKind;
use PublicProjects\MisrAlRaqmAlQawmi\IdentifierException;
use PublicProjects\MisrAlRaqmAlQawmi\MisrAlRaqmAlQawmi;

final class MisrAlRaqmAlQawmiTest extends TestCase
{
    /**
     * Every worked example in spec/index.md, with its documented result (null when valid).
     *
     * @return list<array{string, ?ErrorKind}>
     */
    public static function worked(): array
    {
        return [
            ['29001011234567', null],
            ['19001011234567', ErrorKind::Structure],
            ['29002301234567', ErrorKind::Date],
            ['29001019934567', ErrorKind::Structure],
            ['2900101123456', ErrorKind::Length],
            ['§9001011234567', ErrorKind::Characters],
        ];
    }

    /**
     * Asserts the result of validate for one value; a null expected kind means valid.
     */
    private function expect(string $value, ?ErrorKind $expected): void
    {
        self::assertSame($expected, MisrAlRaqmAlQawmi::validate($value), $value);
    }

    public function testExampleIsValidAndEveryConstructorAgrees(): void
    {
        $this->expect('29001011234567', null);
        self::assertTrue(MisrAlRaqmAlQawmi::isValid('29001011234567'));
        $id = MisrAlRaqmAlQawmi::parse('29001011234567');
        self::assertSame(MisrAlRaqmAlQawmi::compact('29001011234567'), $id->value());
        self::assertSame('29001011234567', $id->value());
        self::assertSame($id->value(), (string) $id);
        $again = MisrAlRaqmAlQawmi::tryParse('29001011234567');
        self::assertNotNull($again);
        self::assertTrue($id->equals($again));
        self::assertTrue($id->equals(MisrAlRaqmAlQawmi::parse(MisrAlRaqmAlQawmi::compact('29001011234567'))));
        self::assertFalse($id->equals($id->value()));
        self::assertSame('"29001011234567"', json_encode($id, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES));
    }

    #[DataProvider('worked')]
    public function testWorkedExamples(string $value, ?ErrorKind $expected): void
    {
        $this->expect($value, $expected);
        self::assertSame($expected === null, MisrAlRaqmAlQawmi::isValid($value));
        if ($expected === null) {
            self::assertSame(MisrAlRaqmAlQawmi::compact($value), MisrAlRaqmAlQawmi::parse($value)->value());
        } else {
            try {
                MisrAlRaqmAlQawmi::parse($value);
                self::fail('parse accepted an invalid value');
            } catch (IdentifierException $e) {
                self::assertSame($expected, $e->kind());
            }
            self::assertNull(MisrAlRaqmAlQawmi::tryParse($value));
        }
    }

    #[DataProvider('worked')]
    public function testCompactIsIdempotent(string $value, ?ErrorKind $expected): void
    {
        $once = MisrAlRaqmAlQawmi::compact($value);
        self::assertSame($once, MisrAlRaqmAlQawmi::compact($once));
        $this->expect($once, $expected);
    }

    public function testValidationIsTotal(): void
    {
        $chars = preg_split('//u', '29001011234567', -1, PREG_SPLIT_NO_EMPTY);
        self::assertIsArray($chars);
        $n = count($chars);
        $values = [];
        for ($i = 0; $i < $n; $i++) {
            foreach (['é', '€', '𝟘', "\0", 'a', 'Z', '-', ' '] as $replacement) {
                $copy = $chars;
                $copy[$i] = $replacement;
                $values[] = implode('', $copy);
            }
        }
        for ($i = 0; $i + 1 < $n; $i++) {
            foreach (['é', 'ß', 'Ñ', '𝟘'] as $replacement) {
                $values[] = implode('', array_slice($chars, 0, $i)) . $replacement . implode('', array_slice($chars, $i + 2));
            }
        }
        for ($k = 0; $k < 40; $k++) {
            foreach (['0', '9', 'A', 'é', '€', '§'] as $c) {
                $values[] = str_repeat($c, $k);
            }
        }
        // Invalid UTF-8 is a PHP string too.
        $values[] = "\xff\xfe";
        foreach ($values as $value) {
            $result = MisrAlRaqmAlQawmi::validate($value);
            self::assertSame($result === null, MisrAlRaqmAlQawmi::isValid($value));
            $once = MisrAlRaqmAlQawmi::compact($value);
            self::assertSame($once, MisrAlRaqmAlQawmi::compact($once));
            self::assertSame($result, MisrAlRaqmAlQawmi::validate($once));
        }
    }

    public function testErrorsNameTheRuleAndNeverEchoTheInput(): void
    {
        $this->expect('§9001011234567', ErrorKind::Characters);
        try {
            MisrAlRaqmAlQawmi::parse('§9001011234567');
            self::fail('parse accepted an invalid value');
        } catch (IdentifierException $e) {
            self::assertSame(ErrorKind::Characters, $e->kind());
            self::assertSame(ErrorKind::Characters->description(), $e->getMessage());
            self::assertStringNotContainsString('§', $e->getMessage());
        }
        self::assertSame('the check digit or check letter does not match', ErrorKind::Checksum->description());
        self::assertSame(
            [ErrorKind::Characters, ErrorKind::Length, ErrorKind::Checksum, ErrorKind::Date, ErrorKind::Structure],
            ErrorKind::cases(),
        );
        foreach (ErrorKind::cases() as $kind) {
            self::assertSame($kind->name, $kind->value);
        }
    }

    // Scheme-specific cases, ported from the Rust crate's tests.

    public function testChecksCenturyDateAndGovernorate(): void
    {
        // Century digit 1 is not issued.
        $this->expect('19001011234567', ErrorKind::Structure);
        // 30 February 1990 is not a real date.
        $this->expect('29002301234567', ErrorKind::Date);
        // Governorate 99 does not exist.
        $this->expect('29001019934567', ErrorKind::Structure);
    }

    public function testCoversWorkedCases(): void
    {
        $this->expect('2900101123456', ErrorKind::Length);
    }
}
