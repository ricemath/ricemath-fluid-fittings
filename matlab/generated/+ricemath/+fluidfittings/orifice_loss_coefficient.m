function [result, err] = orifice_loss_coefficient(d, d_o, c)
% ORIFICE_LOSS_COEFFICIENT orifice: Loss coefficient of an orifice plate; dimensionless K.
% Usage: result = ricemath.fluidfittings.orifice_loss_coefficient(d, d_o, c)
% Input d: real double/single array; length; m for meters, common unit for K.
% Input d_o: real double/single array; length; m for meters, common unit for K.
% Input c: real double/single array; dimensionless.
% Output: broadcast array; single if any input is single.
% Measured: a scalar struct with fields value and std_dev may replace a number;
% the result is then a struct with value, std_dev, gradient and near_limit.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'orifice_loss_coefficient', d, d_o, c);
end
