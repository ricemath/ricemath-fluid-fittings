function [result, err] = diffuser_pipe_reducer(d1, d2, l, fd1, fd2)
% DIFFUSER_PIPE_REDUCER diffuser: K of diffuser pipe reducer; dimensionless K.
% Usage: result = ricemath.fluidfittings.diffuser_pipe_reducer(d1, d2, l, fd1, fd2)
% Input d1: real double/single array; length; m for meters, common unit for K.
% Input d2: real double/single array; length; m for meters, common unit for K.
% Input l: real double/single array; length; m for meters, common unit for K.
% Input fd1: real double/single array; dimensionless.
% Input fd2: real double/single array; dimensionless.
% Output: broadcast array; single if any input is single.
% Measured: a scalar struct with fields value and std_dev may replace a number;
% the result is then a struct with value, std_dev, gradient and near_limit.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'diffuser_pipe_reducer', d1, d2, l, fd1, fd2);
end
