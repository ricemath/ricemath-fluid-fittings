function [result, err] = long_radius_nozzle_coefficient(d, d_o, re_d)
% LONG_RADIUS_NOZZLE_COEFFICIENT nozzle: Discharge coefficient of a long radius nozzle; dimensionless C.
% Usage: result = ricemath.fluidfittings.long_radius_nozzle_coefficient(d, d_o, re_d)
% Input d: real double/single array; length; m for meters, common unit for K.
% Input d_o: real double/single array; length; m for meters, common unit for K.
% Input re_d: real double/single array; dimensionless.
% Output: broadcast array; single if any input is single.
% Measured: a scalar struct with fields value and std_dev may replace a number;
% the result is then a struct with value, std_dev, gradient and near_limit.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'long_radius_nozzle_coefficient', d, d_o, re_d);
end
