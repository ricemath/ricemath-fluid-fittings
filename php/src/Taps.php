<?php

declare(strict_types=1);

namespace RiceMath\FluidFittings;

/** The pressure taps of an orifice plate; the value is the code of the C library. */
enum Taps: int
{
    case Corner = 0;
    case Flange = 1;
    case DAndHalfD = 2;
}
