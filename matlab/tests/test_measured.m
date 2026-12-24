function test_measured()
    % Verify measured struct inputs against the reference table, errors, limits and plain calls.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function result = call_named(name, args)
%!    result = eval(['ricemath.fluidfittings.', name, '(args{:})']);
%!endfunction

%!test
%! % Given the reference table, when structs replace numbers, then value, gradient and variance agree.
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! lines = strsplit(fileread(fullfile(root, 'tests', 'data', 'uncertain_reference.tsv')), "\n");
%! count = 0;
%! for index = 1:numel(lines)
%!     if isempty(lines{index}) || lines{index}(1) == '#'
%!         continue
%!     end
%!     row = strsplit(lines{index}, "\t");
%!     numbers = cellfun(@str2double, row(2:end));
%!     x = numbers(2:2:end);
%!     g = numbers(3:2:end);
%!     plain = call_named(row{1}, num2cell(x));
%!     u = zeros(size(x));
%!     u(1:2:end) = 0.001 * abs(x(1:2:end));
%!     args = cell(size(x));
%!     for k = 1:numel(x)
%!         args{k} = struct('value', x(k), 'std_dev', u(k));
%!     end
%!     r = call_named(row{1}, args);
%!     assert(r.value == plain);
%!     assert(abs(r.value - numbers(1)) <= 1e-9 * max(abs(numbers(1)), 1e-300));
%!     assert(all(abs(r.gradient - g) <= 1e-9 * max(abs(g), 1e-12)));
%!     assert(abs(r.std_dev - sqrt(sum((r.gradient .* u) .^ 2))) <= 1e-9 * r.std_dev + 1e-300);
%!     exact = call_named(row{1}, num2cell(x));
%!     assert(exact == plain);
%!     zero = cellfun(@(v) struct('value', v, 'std_dev', 0), num2cell(x), 'UniformOutput', false);
%!     assert(call_named(row{1}, zero).std_dev == 0);
%!     count = count + 1;
%! end
%! assert(count > 50);

%!test
%! % Given a struct array or a bad deviation, when the function runs, then it rejects the input.
%! f = @(varargin) ricemath.fluidfittings.change_k_basis(varargin{:});
%! bad = {struct('value', {1, 2}, 'std_dev', 0), struct('value', 1), ...
%!        struct('value', 1, 'std_dev', -1), struct('value', 1, 'std_dev', Inf), ...
%!        struct('value', 1, 'std_dev', NaN)};
%! for index = 1:numel(bad)
%!     try
%!         f(bad{index}, 0.025, 0.05);
%!         error('test:missing_error', 'Expected an error');
%!     catch thrown
%!         assert(thrown.identifier, 'ricemath:fluidfittings:invalid_input');
%!         if index >= 3
%!             assert(~isempty(strfind(thrown.message, 'std_dev')));
%!         end
%!     end
%! end
%! try
%!     f(struct('value', -1, 'std_dev', 0), 0.025, 0.05);
%!     error('test:missing_error', 'Expected an error');
%! catch thrown
%!     assert(~isempty(strfind(thrown.message, 'k1')));
%! end

%!test
%! % Given a point near an input limit, when the function runs, then it warns with near_limit.
%! lastwarn('');
%! r = ricemath.fluidfittings.change_k_basis(0.5, struct('value', 0.025, 'std_dev', 0.02), 0.05);
%! [message, identifier] = lastwarn();
%! assert(identifier, 'ricemath:fluidfittings:near_limit');
%! assert(r.near_limit, 'd1');
%! assert(r.value, 8);

%!test
%! % Given plain numbers, when the function runs, then class and bits are those of the plain call.
%! value = ricemath.fluidfittings.change_k_basis(0.5, 0.025, 0.05);
%! assert(class(value), 'double');
%! assert(value, 8);
%! single_value = ricemath.fluidfittings.change_k_basis(single(0.5), 0.025, 0.05);
%! assert(class(single_value), 'single');
