function [result, err] = version()
% VERSION Query the C library version.
% Usage: result = ricemath.fluidfittings.version()
% Output: text or cell array of names.
% Errors: ricemath:fluidfittings:invalid_input for invalid calls.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'version');
end
% drift