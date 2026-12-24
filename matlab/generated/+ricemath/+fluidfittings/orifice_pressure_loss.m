function [result, err] = orifice_pressure_loss(d, d_o, c, dp)
% ORIFICE_PRESSURE_LOSS orifice: Permanent pressure loss of an orifice plate; Pa.
% Usage: result = ricemath.fluidfittings.orifice_pressure_loss(d, d_o, c, dp)
% Input d: real double/single array; length; m for meters, common unit for K.
% Input d_o: real double/single array; length; m for meters, common unit for K.
% Input c: real double/single array; dimensionless.
% Input dp: real double/single array; Pa.
% Output: broadcast array; single if any input is single.
% Measured: a scalar struct with fields value and std_dev may replace a number;
% the result is then a struct with value, std_dev, gradient and near_limit.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'orifice_pressure_loss', d, d_o, c, dp);
end
