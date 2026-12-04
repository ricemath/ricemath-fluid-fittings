function test_pkg(root, mex_file)
    % Exercise installation in a separate Octave process with a private registry.
    % Copyright (c) 2026 Kevin J. Rice
    addpath(fullfile(pwd(), 'matlab/pkg'));
    archive = build_pkg(fullfile(root, 'build'), mex_file);
    pkg('prefix', fullfile(root, 'installed'), fullfile(root, 'arch'));
    pkg('local_list', fullfile(root, 'packages'));
    pkg('install', '-local', archive);
    cleanup = onCleanup(@() pkg('uninstall', '-local', 'ricemath-fluidfittings'));
    pkg('load', 'ricemath-fluidfittings');
    assert(strncmp(which('ricemath_fluidfittings_mex'), root, numel(root)));
    assert(strncmp(which('ricemath_fluidfittings_call'), root, numel(root)));
    assert(ricemath.fluidfittings.expansion_sudden(0.05, 0.1), 0.5625);
    assert(ricemath.fluidfittings.version(), '0.1.0');
end

%!test
%! % Given a package, when installed in isolation, then load and call its MEX.
%! root = tempname();
%! mkdir(root);
%! cleanup = onCleanup(@() rmdir(root, 's'));
%! mex_file = which('ricemath_fluidfittings_mex');
%! expression = sprintf('addpath(fullfile(pwd(), ''matlab/tests'')); test_pkg(''%s'', ''%s'');', ...
%!                      strrep(root, '''', ''''''), strrep(mex_file, '''', ''''''));
%! quoted = strrep(expression, '''', '''"''"''');
%! [status, output] = system(['octave --no-gui --norc --quiet --eval ''', quoted, '''']);
%! assert(status == 0, '%s', output);
%! clear cleanup;
%! assert(exist(root, 'dir'), 0);
