function [result, err] = contraction_conical(d1, d2, angle, fd)
% CONTRACTION_CONICAL contraction: K of a conical contraction; dimensionless K. The angle is in degrees.
% Usage: result = ricemath.fluidfittings.contraction_conical(d1, d2, angle, fd)
% Input d1: real double/single array; length; m for meters, common unit for K.
% Input d2: real double/single array; length; m for meters, common unit for K.
% Input angle: real double/single array; degrees.
% Input fd: real double/single array; dimensionless.
% Output: broadcast array; single if any input is single.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'contraction_conical', d1, d2, angle, fd);
end
