"""Offline numeric test double with nominal and std_dev and first-order operators."""

import math


class Dbl:
    """A linear-propagating number: value, and a coefficient per independent source."""

    def __init__(self, nominal: float, sources: dict[str, float] | None = None) -> None:
        """Store the nominal value and one coefficient per independent source."""
        self.nominal = float(nominal)
        self.sources = dict(sources or {})

    @property
    def std_dev(self) -> float:
        """Return the standard deviation from the independent sources."""
        return math.sqrt(sum(c * c for c in self.sources.values()))

    def __add__(self, other: "Dbl | float") -> "Dbl":
        """Add a double or a plain number."""
        if isinstance(other, Dbl):
            keys = set(self.sources) | set(other.sources)
            return Dbl(
                self.nominal + other.nominal,
                {k: self.sources.get(k, 0.0) + other.sources.get(k, 0.0) for k in keys},
            )
        return Dbl(self.nominal + other, self.sources)

    __radd__ = __add__

    def __neg__(self) -> "Dbl":
        """Negate the value and every coefficient."""
        return Dbl(-self.nominal, {k: -c for k, c in self.sources.items()})

    def __sub__(self, other: "Dbl | float") -> "Dbl":
        """Subtract a double or a plain number."""
        if isinstance(other, Dbl):
            return self + (-other)
        return Dbl(self.nominal - other, self.sources)

    def __rmul__(self, scalar: float) -> "Dbl":
        """Scale the value and every coefficient by a plain number."""
        return Dbl(self.nominal * scalar, {k: c * scalar for k, c in self.sources.items()})

    __mul__ = __rmul__


def make(nominal: float, std_dev: float, name: str) -> Dbl:
    """Build a double with one independent source of the given deviation."""
    return Dbl(nominal, {name: std_dev} if std_dev else {})
