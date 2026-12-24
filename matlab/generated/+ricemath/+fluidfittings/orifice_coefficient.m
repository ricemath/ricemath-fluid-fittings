function [result, err] = orifice_coefficient(d, d_o, re_d, taps)
% ORIFICE_COEFFICIENT orifice: Discharge coefficient of an orifice plate; dimensionless C. `taps` is 0 (corner), 1 (flange) or 2 (D and D/2).
% Usage: result = ricemath.fluidfittings.orifice_coefficient(d, d_o, re_d, taps)
% Input d: real double/single array; length; m for meters, common unit for K.
% Input d_o: real double/single array; length; m for meters, common unit for K.
% Input re_d: real double/single array; dimensionless.
% Input taps: real double/single array; integer code 0..2.
% Output: broadcast array; single if any input is single.
% Measured: a scalar struct with fields value and std_dev may replace a number;
% the result is then a struct with value, std_dev, gradient and near_limit.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'orifice_coefficient', d, d_o, re_d, taps);
end
