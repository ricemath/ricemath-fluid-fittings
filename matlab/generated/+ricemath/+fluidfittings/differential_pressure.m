function [result, err] = differential_pressure(meter, d, d_o, qm, rho, mu, epsilon)
% DIFFERENTIAL_PRESSURE flow: Pressure difference of a meter from the mass flow; Pa. `meter` is 0 to 5 (`RM_FLUIDFITTINGS_METER_*`).
% Usage: result = ricemath.fluidfittings.differential_pressure(meter, d, d_o, qm, rho, mu, epsilon)
% Input meter: real double/single array; integer code 0..5.
% Input d: real double/single array; length; m for meters, common unit for K.
% Input d_o: real double/single array; length; m for meters, common unit for K.
% Input qm: real double/single array; kg/s.
% Input rho: real double/single array; kg/m^3.
% Input mu: real double/single array; Pa s.
% Input epsilon: real double/single array; dimensionless.
% Output: broadcast array; single if any input is single.
% Measured: a scalar struct with fields value and std_dev may replace a number;
% the result is then a struct with value, std_dev, gradient and near_limit.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'differential_pressure', meter, d, d_o, qm, rho, mu, epsilon);
end
