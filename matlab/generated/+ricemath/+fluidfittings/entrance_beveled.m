function [result, err] = entrance_beveled(d, l, angle)
% ENTRANCE_BEVELED entrance: K of a beveled entrance; dimensionless K. The angle is in degrees.
% Usage: result = ricemath.fluidfittings.entrance_beveled(d, l, angle)
% Input d: real double/single array; length; m for meters, common unit for K.
% Input l: real double/single array; length; m for meters, common unit for K.
% Input angle: real double/single array; degrees.
% Output: broadcast array; single if any input is single.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'entrance_beveled', d, l, angle);
end
