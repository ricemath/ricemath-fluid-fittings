function [result, err] = nozzle_expansibility(d, d_o, p1, p2, kappa)
% NOZZLE_EXPANSIBILITY nozzle: Expansibility of a nozzle; dimensionless epsilon.
% Usage: result = ricemath.fluidfittings.nozzle_expansibility(d, d_o, p1, p2, kappa)
% Input d: real double/single array; length; m for meters, common unit for K.
% Input d_o: real double/single array; length; m for meters, common unit for K.
% Input p1: real double/single array; Pa.
% Input p2: real double/single array; Pa.
% Input kappa: real double/single array; dimensionless.
% Output: broadcast array; single if any input is single.
% Measured: a scalar struct with fields value and std_dev may replace a number;
% the result is then a struct with value, std_dev, gradient and near_limit.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'nozzle_expansibility', d, d_o, p1, p2, kappa);
end
