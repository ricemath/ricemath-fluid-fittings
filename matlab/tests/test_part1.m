function test_part1()
    % Test the generated namespace, precision, broadcasting and errors.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! names = ricemath_fluidfittings_mex('functions');
%! [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! assert(sort(strsplit(strtrim(listed))), sort(names(:)'));
%! for index = 1:numel(names)
%!     assert(exist(fullfile('matlab/generated/+ricemath/+fluidfittings', ...
%!                           [names{index}, '.m']), 'file'), 2);
%! end
%! text = fileread('Cargo.toml');
%! version = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.fluidfittings.version(), version{1});

%!test
%! assert(size(ricemath.fluidfittings.pressure_drop([1; 2], 1000, [2, 3, 4])), [2, 3]);
%! assert(ricemath.fluidfittings.pressure_drop([1; 2], 1000, [2, 3]), ...
%!        [2000, 4500; 4000, 9000]);
%! assert(isa(ricemath.fluidfittings.cv_to_kv(single([1, 2])), 'single'));
%! assert(isempty(ricemath.fluidfittings.cv_to_kv(zeros(0, 2))));
%! try
%!     ricemath.fluidfittings.cv_to_kv(-1);
%!     error('test:missing_error', 'Expected an input error');
%! catch fault
%!     assert(fault.identifier, 'ricemath:fluidfittings:invalid_input');
%! end
