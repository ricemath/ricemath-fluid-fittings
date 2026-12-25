function failures = run_tests()
    % Run all MATLAB/Octave binding tests and return the number of failed checks.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for index = 1:numel(files)
        file = fullfile(files(index).folder, files(index).name);
        [passed, total] = test(file, 'quiet');
        if passed < total
            % Name the failed file and show its messages in the log.
            fprintf('FAILED: %s passed %d of %d tests\n', file, passed, total);
            test(file, 'verbose');
        end
        failures = failures + total - passed;
    end
end
