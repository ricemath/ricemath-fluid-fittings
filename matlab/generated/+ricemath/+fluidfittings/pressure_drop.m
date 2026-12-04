function [result, err] = pressure_drop(k, rho, v)
% PRESSURE_DROP basis: Pressure drop from K, density and velocity; Pa.
% Usage: result = ricemath.fluidfittings.pressure_drop(k, rho, v)
% Input k: real double/single array; dimensionless.
% Input rho: real double/single array; kg/m^3.
% Input v: real double/single array; m/s.
% Output: broadcast array; single if any input is single.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'pressure_drop', k, rho, v);
end
