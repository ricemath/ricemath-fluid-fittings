<?php

declare(strict_types=1);

namespace RiceMath\FluidFittings;

/** The kind of a flow meter; the value is the code of the C library. */
enum Meter: int
{
    case OrificeCorner = 0;
    case OrificeFlange = 1;
    case OrificeDAndHalfD = 2;
    case Isa1932Nozzle = 3;
    case LongRadiusNozzle = 4;
    case VenturiNozzle = 5;
}
