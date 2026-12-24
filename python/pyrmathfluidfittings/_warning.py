"""The warning class shared by the pyo3 layer and the ctypes layer."""


class NearLimitWarning(UserWarning):
    """An input interval, or a seam near an input, limits the propagated deviation."""
