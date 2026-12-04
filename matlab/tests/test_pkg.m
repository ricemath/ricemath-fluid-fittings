function test_pkg(root, mex_file)
    % Exercise installation in a separate Octave process with a private registry.
    % Copyright (c) 2026 Kevin J. Rice
    addpath(fullfile(pwd(), 'matlab/pkg'));
    archive = build_pkg(fullfile(root, 'build'), mex_file);
    assert(numel(dir(fullfile(root, 'build'))) == 3, 'Staging folder was not removed');
    unpacked = fullfile(root, 'unpacked');
    untar(archive, unpacked);
    package = dir(fullfile(unpacked, 'ricemath-fluidfittings-*'));
    package = fullfile(unpacked, package(1).name);
    assert(fileread(fullfile(package, 'LICENSE-MIT')), fileread('LICENSE-MIT'));
    assert(fileread(fullfile(package, 'LICENSE-APACHE')), fileread('LICENSE-APACHE'));
    assert(fileread(fullfile(package, 'COPYING')), fileread('LICENSE-MIT'));
    index = fileread(fullfile(package, 'INDEX'));
    [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    for name = strsplit(strtrim(listed))
        assert(~isempty(strfind(index, [' ricemath.fluidfittings.', name{1}, newline()])));
    end
    pkg('prefix', fullfile(root, 'installed'), fullfile(root, 'arch'));
    pkg('local_list', fullfile(root, 'packages'));
    pkg('install', '-local', archive);
    cleanup = onCleanup(@() pkg('uninstall', '-local', 'ricemath-fluidfittings'));
    pkg('load', 'ricemath-fluidfittings');
    assert(strncmp(which('ricemath_fluidfittings_mex'), root, numel(root)));
    assert(strncmp(which('ricemath_fluidfittings_call'), root, numel(root)));
    assert(ricemath.fluidfittings.expansion_sudden(0.05, 0.1), 0.5625);
    cargo = fileread('Cargo.toml');
    version = regexp(cargo, 'version = "([^"]+)"', 'tokens', 'once');
    assert(ricemath.fluidfittings.version(), version{1});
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

%!test
%! % Given a checkout output path, when building, then reject it before any write.
%! original_path = path();
%! cleanup = onCleanup(@() path(original_path));
%! addpath(fullfile(pwd(), 'matlab/pkg'));
%! forbidden = fullfile(pwd(), 'matlab/pkg/not-created');
%! assert(exist(forbidden, 'dir'), 0);
%! try
%!     build_pkg(forbidden, which('ricemath_fluidfittings_mex'));
%!     error('test:missing_failure', 'Expected a checkout output rejection');
%! catch fault
%!     assert(fault.identifier, 'ricemath:package:location');
%! end
%! assert(exist(forbidden, 'dir'), 0);
%! description = fileread('matlab/pkg/DESCRIPTION');
%! cargo = fileread('Cargo.toml');
%! version = regexp(cargo, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(~isempty(strfind(description, ['Version: ', version{1}, newline()])));
%! licence = fileread('LICENSE-MIT');
%! copyright = regexp(licence, 'Copyright[^\n]+', 'match', 'once');
%! for field = {'Author', 'Maintainer'}
%!     assert(~isempty(strfind(description, [field{1}, ': ', copyright, newline()])));
%! end
