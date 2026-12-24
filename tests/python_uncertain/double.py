"""Offline numeric test double with nominal and std_dev and first-order operators."""

import math


class Dbl:
    """A linear-propagating number: value, and a coefficient per independent source."""

    def __init__(self, nominal, sources=None):
        self.nominal = float(nominal)
        self.sources = dict(sources or {})

    @property
    def std_dev(self):
        return math.sqrt(sum(c * c for c in self.sources.values()))

    def __add__(self, other):
        if isinstance(other, Dbl):
            keys = set(self.sources) | set(other.sources)
            return Dbl(
                self.nominal + other.nominal,
                {k: self.sources.get(k, 0.0) + other.sources.get(k, 0.0) for k in keys},
            )
        return Dbl(self.nominal + other, self.sources)

    __radd__ = __add__

    def __neg__(self):
        return Dbl(-self.nominal, {k: -c for k, c in self.sources.items()})

    def __sub__(self, other):
        if isinstance(other, Dbl):
            return self + (-other)
        return Dbl(self.nominal - other, self.sources)

    def __rmul__(self, scalar):
        return Dbl(self.nominal * scalar, {k: c * scalar for k, c in self.sources.items()})

    __mul__ = __rmul__


def make(nominal, std_dev, name):
    """A double with one independent source of the given deviation."""
    return Dbl(nominal, {name: std_dev} if std_dev else {})
