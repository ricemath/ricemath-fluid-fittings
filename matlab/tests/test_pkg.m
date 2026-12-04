function test_pkg(action, root, original)
    % Restore package configuration and remove only the temporary test folders.
    % Copyright (c) 2026 Kevin J. Rice
    if strcmp(action, 'restore')
        try
            pkg('uninstall', '-local', 'ricemath-fluidfittings');
        catch
            % Installation may have failed before registration.
        end
        pkg('prefix', original.prefix, original.archprefix);
        pkg('local_list', original.list);
        path(original.path);
        rmdir(root, 's');
    end
end

%!test
%! % Given a package, when installed in isolation, then load and call its MEX.
%! original.path = path();
%! [original.prefix, original.archprefix] = pkg('prefix');
%! original.list = pkg('local_list');
%! root = tempname();
%! mkdir(root);
%! cleanup = onCleanup(@() test_pkg('restore', root, original));
%! addpath('matlab/pkg');
%! archive = build_pkg(fullfile(root, 'build'), which('ricemath_fluidfittings_mex'));
%! assert(exist(archive, 'file'), 2);
%! pkg('prefix', fullfile(root, 'installed'), fullfile(root, 'arch'));
%! pkg('local_list', fullfile(root, 'packages'));
%! pkg('install', '-local', archive);
%! rmpath('matlab/src', 'matlab/generated', 'target/matlab');
%! clear ricemath_fluidfittings_mex;
%! pkg('load', 'ricemath-fluidfittings');
%! assert(strncmp(which('ricemath_fluidfittings_mex'), root, numel(root)));
%! assert(strncmp(which('ricemath_fluidfittings_call'), root, numel(root)));
%! assert(ricemath.fluidfittings.expansion_sudden(0.05, 0.1), 0.5625);
%! assert(ricemath.fluidfittings.version(), '0.1.0');
%! clear cleanup;
%! assert(exist(root, 'dir'), 0);
