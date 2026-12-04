function [result, err] = entrance_angled(angle)
% ENTRANCE_ANGLED entrance: K of an angled entrance; dimensionless K. The angle is in degrees.
% Usage: result = ricemath.fluidfittings.entrance_angled(angle)
% Input angle: real double/single array; degrees.
% Output: broadcast array; single if any input is single.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'entrance_angled', angle);
end
