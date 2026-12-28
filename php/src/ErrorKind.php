<?php

declare(strict_types=1);

namespace RiceMath\Dimensional;

/** The kind of an error. The values 1 to 8 are the kinds of the C library. */
enum ErrorKind: int
{
    case Loader = 0;
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;
    case BadStdDev = 6;
    case BadCorrelation = 7;
    case Unavailable = 8;
}
