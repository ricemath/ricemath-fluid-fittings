function result = functions()
% FUNCTIONS Query the C library functions.
% Usage: result = ricemath.fluidfittings.functions()
% Output: text or cell array of names.
% Errors: ricemath:fluidfittings:invalid_input for invalid calls.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidfittings_call('functions');
end
