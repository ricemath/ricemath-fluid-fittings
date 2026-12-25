function test_part1(path, text)
    % Test the generated namespace, precision, broadcasting and errors.
    % Copyright (c) 2026 Kevin J. Rice
    file = fopen(path, 'w');
    fwrite(file, text);
    fclose(file);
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
%! assert(isa(ricemath.fluidfittings.cv_to_k(single([1, 2]), 0.05), 'single'));
%! assert(isempty(ricemath.fluidfittings.cv_to_k(zeros(0, 2), 0.05)));
%! try
%!     ricemath.fluidfittings.cv_to_k(-1, 0.05);
%!     error('test:missing_error', 'Expected an input error');
%! catch fault
%!     assert(fault.identifier, 'ricemath:fluidfittings:invalid_input');
%! end

%!test
%! % Expected bits come from the single native Rust fixture_results run in the gate.
%! rows = strsplit(fileread(getenv('RICEMATH_FLUID_FITTINGS_RESULTS')), '\n');
%! names = {'cv_to_k', 'pressure_drop', 'expansion_sudden'};
%! for precision = {'f64', 'f32'}
%!     for index = 1:3
%!         numbers = [5, 7, 9];
%!         prefix = sprintf('R\t%s\t%d\t', precision{1}, numbers(index));
%!         row = rows{find(strncmp(rows, prefix, numel(prefix)), 1)};
%!         fields = strsplit(row, '\t');
%!         args = num2cell(hex2num(char(strsplit(fields{5}, ',')))');
%!         if strcmp(precision{1}, 'f32')
%!             args = cellfun(@single, args, 'UniformOutput', false);
%!         end
%!         result = feval(['ricemath.fluidfittings.', names{index}], args{:});
%!         expected = hex2num(fields{6});
%!         assert(typecast(double(result), 'uint64'), typecast(expected, 'uint64'));
%!     end
%! end

%!test
%! path = 'matlab/generated/+ricemath/+fluidfittings/version.m';
%! original = fileread(path);
%! cleanup = onCleanup(@() test_part1(path, original));
%! test_part1(path, [original, '% drift']);
%! [status, difference] = system('python3 -I tools/matlab/gen_mex.py --check');
%! assert(status, 1);
%! assert(~isempty(strfind(difference, '-% drift')));
%! clear cleanup;
%! [status, ~] = system('python3 -I tools/matlab/gen_mex.py --check');
%! assert(status, 0);

%!test
%! calls = {@() ricemath.fluidfittings.cv_to_k(int32(1), 0.05), ...
%!          @() ricemath.fluidfittings.orifice_coefficient(0.1, 0.05, 1e5, 0.5), ...
%!          @() ricemath_fluidfittings_mex('unknown'), ...
%!          @() ricemath_fluidfittings_mex('cv_to_k')};
%! for index = 1:numel(calls)
%!     try
%!         calls{index}();
%!         error('test:missing_error', 'Expected an input error');
%!     catch fault
%!         assert(fault.identifier, 'ricemath:fluidfittings:invalid_input');
%!     end
%! end
