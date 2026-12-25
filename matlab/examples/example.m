% Typical fitting and meter calls, including the two-output error form.
% Copyright (c) 2026 Kevin J. Rice
fprintf('cv_to_k(10, 0.05) = %.12g\n', ricemath.fluidfittings.cv_to_k(10, 0.05));
k = ricemath.fluidfittings.expansion_sudden(0.05, 0.1);
fprintf('expansion_sudden(0.05, 0.1) = %.12g\n', k);
fprintf('pressure_drop = %.12g Pa\n', ricemath.fluidfittings.pressure_drop(k, 1000, 2));
fprintf('orifice_coefficient = %.12g\n', ...
        ricemath.fluidfittings.orifice_coefficient(0.1, 0.05, 1e5, 0));
fprintf('mass_flow = %.12g kg/s\n', ...
        ricemath.fluidfittings.mass_flow(0, 0.1, 0.05, 100, 1000, 0.001, 1));
[result, fault] = ricemath.fluidfittings.k_to_cv(-1, 0.1);
fprintf('k_to_cv(-1, 0.1): status=%.12g kind=%s field=%s\n', ...
        fault.status, fault.kind_name, fault.field);
fprintf('reason=%s\n', fault.reason);
