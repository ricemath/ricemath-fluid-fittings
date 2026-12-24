function [result, err] = kv_to_cv(kv)
% KV_TO_CV valve: Cv from Kv; US gal/min.
% Usage: result = ricemath.fluidfittings.kv_to_cv(kv)
% Input kv: real double/single array; m^3/h.
% Output: broadcast array; single if any input is single.
% Measured: a scalar struct with fields value and std_dev may replace a number;
% the result is then a struct with value, std_dev, gradient and near_limit.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'kv_to_cv', kv);
end
