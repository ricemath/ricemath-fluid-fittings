function [result, err] = k_from_pressure_drop(dp, rho, v)
% K_FROM_PRESSURE_DROP basis: K from pressure drop, density and velocity; dimensionless K.
% Usage: result = ricemath.fluidfittings.k_from_pressure_drop(dp, rho, v)
% Input dp: real double/single array; Pa.
% Input rho: real double/single array; kg/m^3.
% Input v: real double/single array; m/s.
% Output: broadcast array; single if any input is single.
% Measured: a scalar struct with fields value and std_dev may replace a number;
% the result is then a struct with value, std_dev, gradient and near_limit.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'k_from_pressure_drop', dp, rho, v);
end
