function [result, err] = mass_flow(meter, d, d_o, dp, rho, mu, epsilon)
% MASS_FLOW flow: Mass flow of a meter from the pressure difference; kg/s. `meter` is 0 to 5 (`RM_FLUIDFITTINGS_METER_*`).
% Usage: result = ricemath.fluidfittings.mass_flow(meter, d, d_o, dp, rho, mu, epsilon)
% Input meter: real double/single array; integer code 0..5.
% Input d: real double/single array; length; m for meters, common unit for K.
% Input d_o: real double/single array; length; m for meters, common unit for K.
% Input dp: real double/single array; Pa.
% Input rho: real double/single array; kg/m^3.
% Input mu: real double/single array; Pa s.
% Input epsilon: real double/single array; dimensionless.
% Output: broadcast array; single if any input is single.
% Measured: a scalar struct with fields value and std_dev may replace a number;
% the result is then a struct with value, std_dev, gradient and near_limit.
% Errors: ricemath:fluidfittings:<C kind>; message gives field and reason.
% Copyright (c) 2026 Kevin J. Rice
[result, err] = ricemath_fluidfittings_call(nargout, 'mass_flow', meter, d, d_o, dp, rho, mu, epsilon);
end
