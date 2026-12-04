function result = contraction_sudden(d1, d2)
% CONTRACTION_SUDDEN contraction: K of a sudden contraction; dimensionless K.
% Usage: result = ricemath.fluidfittings.contraction_sudden(d1, d2)
% Input d1: real double/single array; length; m for meters, common unit for K.
% Input d2: real double/single array; length; m for meters, common unit for K.
% Output: broadcast array; single if any input is single.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidfittings_call('contraction_sudden', d1, d2);
end
