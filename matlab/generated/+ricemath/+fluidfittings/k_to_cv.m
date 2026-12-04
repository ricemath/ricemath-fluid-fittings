function [result, err] = k_to_cv(k, d)
% K_TO_CV valve: Cv from K and the pipe diameter; US gal/min.
% Usage: result = ricemath.fluidfittings.k_to_cv(k, d)
% Input k: real double/single array; dimensionless.
% Input d: real double/single array; length; m for meters, common unit for K.
% Output: broadcast array; single if any input is single.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'k_to_cv', k, d);
end
