function [result, err] = venturi_nozzle_coefficient(d, d_o)
% VENTURI_NOZZLE_COEFFICIENT nozzle: Discharge coefficient of a venturi nozzle; dimensionless C.
% Usage: result = ricemath.fluidfittings.venturi_nozzle_coefficient(d, d_o)
% Input d: real double/single array; length; m for meters, common unit for K.
% Input d_o: real double/single array; length; m for meters, common unit for K.
% Output: broadcast array; single if any input is single.
% Measured: a scalar struct with fields value and std_dev may replace a number;
% the result is then a struct with value, std_dev, gradient and near_limit.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'venturi_nozzle_coefficient', d, d_o);
end
