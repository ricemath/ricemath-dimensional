<?php

declare(strict_types=1);

// Given bad input, when a call runs, then DimensionalException names the kind and the field.
require __DIR__ . '/bootstrap.php';

use RiceMath\Dimensional\Dimension;
use RiceMath\Dimensional\Dimensional;
use RiceMath\Dimensional\DimensionalException;
use RiceMath\Dimensional\ErrorKind;
use RiceMath\Dimensional\Measured;

try {
    Dimensional::reynolds(-1.0, 1.5, 0.05, 0.001002);
    Check::that(false, 'a negative density gave no error');
} catch (DimensionalException $e) {
    Check::that($e->kind === ErrorKind::InvalidInput, 'kind of a negative density');
    Check::that($e->field === 'rho', 'field of a negative density: ' . $e->field);
    Check::that($e->parameter === 0, 'parameter of a negative density');
    Check::that($e->reason !== '', 'reason is empty');
}
try {
    Dimensional::reynolds(1.0, 1.5, 1.0e308, 1.0e-308);
    Check::that(false, 'an overflow gave no error');
} catch (DimensionalException $e) {
    Check::that($e->kind === ErrorKind::NoValue, 'kind of an overflow: ' . $e->kind->name);
}
try {
    Dimensional::reynoldsU(
        Measured::exact(998.2),
        new Measured(1.5, -1.0),
        Measured::exact(0.05),
        Measured::exact(0.001002),
    );
    Check::that(false, 'a negative standard deviation gave no error');
} catch (DimensionalException $e) {
    Check::that($e->kind === ErrorKind::BadStdDev, 'kind of a bad standard deviation');
    Check::that($e->field === 'std_dev', 'field of a bad standard deviation: ' . $e->field);
    Check::that($e->parameter === 1, 'parameter of a bad standard deviation');
}
try {
    Dimensional::reynoldsPropagate([1.0, 1.0], [0.0, 0.0], null);
    Check::that(false, 'a short array gave no error');
} catch (DimensionalException $e) {
    Check::that($e->kind === ErrorKind::InvalidInput, 'kind of a short array');
}
try {
    Dimensional::rank([]);
    Check::that(false, 'an empty list gave no error');
} catch (DimensionalException $e) {
    Check::that($e->kind === ErrorKind::InvalidInput, 'kind of an empty list');
}
try {
    Dimensional::parseDimension('not a dimension');
    Check::that(false, 'bad text gave no error');
} catch (DimensionalException $e) {
    Check::that($e->kind === ErrorKind::InvalidInput, 'kind of bad text');
}
try {
    Dimensional::rationalNew(1, 0);
    Check::that(false, 'a zero denominator gave no error');
} catch (DimensionalException $e) {
    Check::that($e->kind === ErrorKind::InvalidInput, 'kind of a zero denominator');
}
// A call that works leaves no state: the same call after an error succeeds.
$ok = Dimensional::reynolds(998.2, 1.5, 0.05, 0.001002);
Check::that(abs($ok - 74715.56886227545) < 1e-9, 'a call after an error');
$u = Dimensional::reynoldsU(
    Measured::exact(998.2),
    new Measured(1.5, 0.03),
    Measured::exact(0.05),
    Measured::exact(0.001002),
);
Check::that($u->value === $ok, 'the measured value has the bits of the plain call');
Check::that($u->stdDev > 0.0 && $u->note === 0 && $u->noteText() === 'none', 'measured result');
$p = Dimensional::reynoldsPropagate([998.2, 1.5, 0.05, 0.001002], [0.0, 0.03, 0.0, 0.0], null);
Check::that(count($p->gradient) === 4, 'gradient has 4 entries');
Check::that($p->stdDev === $u->stdDev, 'propagate and measured agree');
// Functions that the replay files do not cover.
$a = Dimensional::rationalNew(1, 2);
$b = Dimensional::rationalNew(1, 3);
Check::that(Dimensional::rationalCheckedAdd($a, $b)->toString() === '5/6', 'rational add');
Check::that(Dimensional::rationalCheckedSub($a, $b)->toString() === '1/6', 'rational sub');
Check::that(Dimensional::rationalCheckedMul($a, $b)->toString() === '1/6', 'rational mul');
Check::that(Dimensional::rationalCheckedDiv($a, $b)->toString() === '3/2', 'rational div');
Check::that(Dimensional::rationalCheckedNeg($a)->toString() === '-1/2', 'rational neg');
$length = Dimensional::parseDimension('L');
$time = Dimensional::parseDimension('T');
Check::that(Dimensional::dimensionProduct($length, $time)->toString() === '0,1,1,0,0,0,0', 'product');
Check::that(Dimensional::dimensionQuotient($length, $time)->toString() === '0,1,-1,0,0,0,0', 'quotient');
Check::that(Dimensional::dimensionPower($length, 2)->toString() === '0,2,0,0,0,0,0', 'power');
Check::that(Dimensional::echelonForm([$length, $time])->rank === 2, 'echelon rank');
Check::that(Dimensional::catalogLen() > 0 && Dimensional::version() !== '', 'catalog and version');
Check::that(Dimension::class !== '', 'class exists');
Check::finish('errors');
