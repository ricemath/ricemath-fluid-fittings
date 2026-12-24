function [result, err] = expansion_sudden(d1, d2)
% EXPANSION_SUDDEN expansion: K of a sudden expansion from inlet and outlet diameters; dimensionless K.
% Usage: result = ricemath.fluidfittings.expansion_sudden(d1, d2)
% Input d1: real double/single array; length; m for meters, common unit for K.
% Input d2: real double/single array; length; m for meters, common unit for K.
% Output: broadcast array; single if any input is single.
% Measured: a scalar struct with fields value and std_dev may replace a number;
% the result is then a struct with value, std_dev, gradient and near_limit.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'expansion_sudden', d1, d2);
end
