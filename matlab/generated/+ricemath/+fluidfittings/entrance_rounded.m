function [result, err] = entrance_rounded(d, rc)
% ENTRANCE_ROUNDED entrance: K of a rounded entrance; dimensionless K.
% Usage: result = ricemath.fluidfittings.entrance_rounded(d, rc)
% Input d: real double/single array; length; m for meters, common unit for K.
% Input rc: real double/single array; length; m for meters, common unit for K.
% Output: broadcast array; single if any input is single.
% Measured: a scalar struct with fields value and std_dev may replace a number;
% the result is then a struct with value, std_dev, gradient and near_limit.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'entrance_rounded', d, rc);
end
