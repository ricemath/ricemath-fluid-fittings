function [result, err] = bend_rounded(d, rc, angle, fd)
% BEND_ROUNDED bend: K of a rounded bend; dimensionless K. The angle is in degrees.
% Usage: result = ricemath.fluidfittings.bend_rounded(d, rc, angle, fd)
% Input d: real double/single array; length; m for meters, common unit for K.
% Input rc: real double/single array; length; m for meters, common unit for K.
% Input angle: real double/single array; degrees.
% Input fd: real double/single array; dimensionless.
% Output: broadcast array; single if any input is single.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'bend_rounded', d, rc, angle, fd);
end
