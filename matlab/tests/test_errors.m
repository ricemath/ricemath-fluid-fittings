function test_errors()
    % Verify the public two-output form preserves the C error detail.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given invalid K, when two outputs are requested, then return the C fault.
%! [result, fault] = ricemath.fluidfittings.k_to_kv(-1, 0.1);
%! assert(isempty(result));
%! assert(fault.status, 257);
%! assert(fault.kind_name, 'invalid_input');
%! assert(fault.field, 'k');
%! assert(fault.reason, 'must be finite and greater than 0');
%! assert(fault.message, 'invalid input k: must be finite and greater than 0');
%! assert(~isfield(fault, 'expected'));
%! assert(~isfield(fault, 'found'));
%! assert(~isfield(fault, 'index'));
%! assert(~isfield(fault, 'expected_value'));
%! assert(~isfield(fault, 'found_value'));

%!test
%! % Given overflow, when either output form runs, then preserve NoValue text.
%! [result, fault] = ricemath.fluidfittings.pressure_drop(realmax, realmax, 2);
%! assert(isempty(result));
%! assert(fault.status, 2);
%! assert(fault.field, '');
%! assert(fault.reason, 'the result is not a finite value of the type');
%! assert(fault.message, ['no value: ', fault.reason]);
%! try
%!     ricemath.fluidfittings.pressure_drop(realmax, realmax, 2);
%!     error('test:missing_error', 'Expected NoValue');
%! catch thrown
%!     assert(thrown.identifier, 'ricemath:fluidfittings:no_value');
%!     assert(thrown.message, fault.message);
%! end

%!test
%! % Given invalid input, when one output runs, then throw Rust Display text.
%! try
%!     ricemath.fluidfittings.k_to_kv(-1, 0.1);
%!     error('test:missing_error', 'Expected InvalidInput');
%! catch thrown
%!     assert(thrown.identifier, 'ricemath:fluidfittings:invalid_input');
%!     assert(thrown.message, 'invalid input k: must be finite and greater than 0');
%! end
%! [result, fault] = ricemath.fluidfittings.cv_to_kv(1);
%! assert(~isempty(result) && isempty(fault));
%! [result, fault] = ricemath.fluidfittings.cv_to_kv([1, -1, 2]);
%! assert(isempty(result) && fault.status == 257);
%! [result, fault] = ricemath.fluidfittings.cv_to_kv(zeros(0, 2));
%! assert(size(result), [0, 2]);
%! assert(isempty(fault));
