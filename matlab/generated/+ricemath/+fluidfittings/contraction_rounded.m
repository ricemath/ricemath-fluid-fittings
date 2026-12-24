function [result, err] = contraction_rounded(d1, d2, rc)
% CONTRACTION_ROUNDED contraction: K of a rounded contraction; dimensionless K.
% Usage: result = ricemath.fluidfittings.contraction_rounded(d1, d2, rc)
% Input d1: real double/single array; length; m for meters, common unit for K.
% Input d2: real double/single array; length; m for meters, common unit for K.
% Input rc: real double/single array; length; m for meters, common unit for K.
% Output: broadcast array; single if any input is single.
% Measured: a scalar struct with fields value and std_dev may replace a number;
% the result is then a struct with value, std_dev, gradient and near_limit.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'contraction_rounded', d1, d2, rc);
end
