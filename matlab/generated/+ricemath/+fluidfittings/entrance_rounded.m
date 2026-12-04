function result = entrance_rounded(d, rc)
% ENTRANCE_ROUNDED entrance: K of a rounded entrance; dimensionless K.
% Usage: result = ricemath.fluidfittings.entrance_rounded(d, rc)
% Input d: real double/single array; length; m for meters, common unit for K.
% Input rc: real double/single array; length; m for meters, common unit for K.
% Output: broadcast array; single if any input is single.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidfittings_call('entrance_rounded', d, rc);
end
