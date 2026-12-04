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
