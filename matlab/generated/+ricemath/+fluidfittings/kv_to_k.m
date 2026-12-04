function result = kv_to_k(kv, d)
% KV_TO_K valve: K from Kv and the pipe diameter; dimensionless K.
% Usage: result = ricemath.fluidfittings.kv_to_k(kv, d)
% Input kv: real double/single array; m^3/h.
% Input d: real double/single array; length; m for meters, common unit for K.
% Output: broadcast array; single if any input is single.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidfittings_call('kv_to_k', kv, d);
end
