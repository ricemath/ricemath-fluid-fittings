function [result, err] = cv_to_kv(cv)
% CV_TO_KV valve: Kv from Cv; m^3/h.
% Usage: result = ricemath.fluidfittings.cv_to_kv(cv)
% Input cv: real double/single array; US gal/min.
% Output: broadcast array; single if any input is single.
% Measured: a scalar struct with fields value and std_dev may replace a number;
% the result is then a struct with value, std_dev, gradient and near_limit.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'cv_to_kv', cv);
end
