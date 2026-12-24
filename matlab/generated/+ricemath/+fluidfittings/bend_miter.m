function [result, err] = bend_miter(angle)
% BEND_MITER bend: K of a miter bend; dimensionless K. The angle is in degrees.
% Usage: result = ricemath.fluidfittings.bend_miter(angle)
% Input angle: real double/single array; degrees.
% Output: broadcast array; single if any input is single.
% Measured: a scalar struct with fields value and std_dev may replace a number;
% the result is then a struct with value, std_dev, gradient and near_limit.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'bend_miter', angle);
end
