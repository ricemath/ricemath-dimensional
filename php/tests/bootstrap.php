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
