function [result, err] = entrance_sharp()
% ENTRANCE_SHARP entrance: K of a sharp entrance; dimensionless K.
% Usage: result = ricemath.fluidfittings.entrance_sharp()
% Output: broadcast array; single if any input is single.
% Measured inputs: not available for this function.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'entrance_sharp');
end
