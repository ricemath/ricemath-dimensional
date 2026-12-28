<?php

declare(strict_types=1);

// Load the package classes without Composer and make every PHP notice an error.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): never {
    throw new ErrorException($text, 0, $no, $file, $line);
});
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Dimensional\\';
    if (str_starts_with($class, $prefix)) {
        require_once dirname(__DIR__) . '/src/' . substr($class, strlen($prefix)) . '.php';
    }
});

/** Count and report the checks of one test program. */
final class Check
{
    public static int $count = 0;
    /** @var list<string> */
    public static array $failures = [];

    public static function that(bool $ok, string $text): void
    {
        self::$count++;
        if (!$ok && count(self::$failures) < 20) {
            self::$failures[] = $text;
        }
    }

    public static function finish(string $name): never
    {
        if (self::$failures !== []) {
            fwrite(STDERR, "$name FAILED:\n" . implode("\n", self::$failures) . "\n");
            exit(1);
        }
        echo "$name: " . self::$count . " checks pass\n";
        exit(0);
    }
}

/** Read the function names of the C headers and the names that the package leaves out. */
final class Headers
{
    /** @return list<string> the names of the functions in the C headers */
    public static function functions(): array
    {
        $names = [];
        foreach (['ricemath_dimensional.h', 'ricemath_dimensional_uncertain.h'] as $file) {
            $text = (string) file_get_contents(dirname(__DIR__, 2) . '/capi/include/' . $file);
            preg_match_all(
                '/^(?:int32_t|size_t|const char \*)\s*(rm_dimensional_\w+)\(/m',
                $text,
                $match,
            );
            array_push($names, ...$match[1]);
        }
        return array_values(array_unique($names));
    }

    /** @return array<string, string> function name to reason */
    public static function left(): array
    {
        $left = [];
        $path = dirname(__DIR__) . '/not-in-this-package.tsv';
        foreach (file($path, FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
            if ($line[0] === '#') {
                continue;
            }
            $parts = explode("\t", $line, 2);
            $left[$parts[0]] = $parts[1] ?? '';
        }
        return $left;
    }

    /** The PHP method name of a C function. */
    public static function method(string $function): string
    {
        $parts = explode('_', substr($function, strlen('rm_dimensional_')));
        return $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
    }
}
