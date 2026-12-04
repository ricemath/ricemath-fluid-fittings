function [result, err] = contraction_beveled(d1, d2, l, angle)
% CONTRACTION_BEVELED contraction: K of contraction beveled; dimensionless K.
% Usage: result = ricemath.fluidfittings.contraction_beveled(d1, d2, l, angle)
% Input d1: real double/single array; length; m for meters, common unit for K.
% Input d2: real double/single array; length; m for meters, common unit for K.
% Input l: real double/single array; length; m for meters, common unit for K.
% Input angle: real double/single array; degrees.
% Output: broadcast array; single if any input is single.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'contraction_beveled', d1, d2, l, angle);
end
