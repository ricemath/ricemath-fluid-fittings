function [result, err] = entrance_distance(d, t)
% ENTRANCE_DISTANCE entrance: K of an entrance with a protruding pipe; dimensionless K.
% Usage: result = ricemath.fluidfittings.entrance_distance(d, t)
% Input d: real double/single array; length; m for meters, common unit for K.
% Input t: real double/single array; length; m for meters, common unit for K.
% Output: broadcast array; single if any input is single.
% Measured: a scalar struct with fields value and std_dev may replace a number;
% the result is then a struct with value, std_dev, gradient and near_limit.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'entrance_distance', d, t);
end
