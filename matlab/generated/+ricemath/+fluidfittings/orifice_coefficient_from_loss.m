function [result, err] = orifice_coefficient_from_loss(d, d_o, k)
% ORIFICE_COEFFICIENT_FROM_LOSS orifice: Discharge coefficient of an orifice plate from its loss coefficient; dimensionless C.
% Usage: result = ricemath.fluidfittings.orifice_coefficient_from_loss(d, d_o, k)
% Input d: real double/single array; length; m for meters, common unit for K.
% Input d_o: real double/single array; length; m for meters, common unit for K.
% Input k: real double/single array; dimensionless.
% Output: broadcast array; single if any input is single.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'orifice_coefficient_from_loss', d, d_o, k);
end
