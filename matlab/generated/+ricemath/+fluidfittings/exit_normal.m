function [result, err] = exit_normal()
% EXIT_NORMAL entrance: K of a normal exit; dimensionless K.
% Usage: result = ricemath.fluidfittings.exit_normal()
% Output: broadcast array; single if any input is single.
% Measured inputs: not available for this function.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'exit_normal');
end
