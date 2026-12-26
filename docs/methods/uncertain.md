# Methods: Measured (src/uncertain.rs)

A `Measured<T>` holds a value and a standard deviation (both T).

## new

`Measured::new(value, std_dev)` returns the pair when std_dev is finite and not negative; otherwise `UncertainError::BadStdDev`. The value is not checked.

## exact

`Measured::exact(value)` returns the pair with standard deviation 0.

## accessors

`value()` and `std_dev()` return the stored field. No calculation, no error.
