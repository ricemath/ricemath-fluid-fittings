function test_docs(document, script, output)
    % Compare the example blocks and report the first differing output line.
    % Copyright (c) 2026 Kevin J. Rice
    code = regexp(document, '```matlab\n(.*?)```', 'tokens', 'once');
    assert(~isempty(code), 'Missing MATLAB example block');
    assert(code{1}, script);
    marker = '<!-- expected output of matlab/examples/example.m -->';
    block = regexp(document, [marker, '\s*```text\n(.*?)```'], 'tokens', 'once');
    assert(~isempty(block), 'Missing expected output block');
    expected = strsplit(block{1}, '\n');
    actual = strsplit(output, '\n');
    for index = 1:max(numel(expected), numel(actual))
        assert(index <= numel(expected) && index <= numel(actual) && ...
               strcmp(expected{index}, actual{index}), ...
               'Example output differs at line %d', index);
    end
end

%!test
%! % Given the document, when the example runs, then its code and output agree.
%! document = fileread('docs/matlab.md');
%! script = fileread('matlab/examples/example.m');
%! output = evalc(script);
%! test_docs(document, script, output);
%! [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! for name = strsplit(strtrim(listed))
%!     assert(~isempty(strfind(document, ['`ricemath.fluidfittings.', name{1}, '('])));
%! end

%!test
%! % Given altered documented output, when checked, then name the changed line.
%! script = fileread('matlab/examples/example.m');
%! document = fileread('docs/matlab.md');
%! output = evalc(script);
%! altered = strrep(document, 'cv_to_k(10, 0.05) = 133.', 'cv_to_k(10, 0.05) = 134.');
%! assert(~strcmp(document, altered));
%! try
%!     test_docs(altered, script, output);
%!     error('test:missing_failure', 'Expected an output mismatch');
%! catch fault
%!     assert(~isempty(strfind(fault.message, 'Example output differs at line 1')));
%! end
