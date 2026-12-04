function archive = build_pkg(out_dir, mex_file)
    % Build a platform-specific Octave tarball without writing into the checkout.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if ~exist(mex_file, 'file')
        error('ricemath:package:mex', 'MEX file does not exist');
    end
    out_dir = make_absolute_filename(out_dir);
    reject_checkout(out_dir, root);
    mkdir(out_dir);
    out_dir = canonicalize_file_name(out_dir);
    reject_checkout(out_dir, root);
    description = fileread(fullfile(root, 'matlab/pkg/DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    name = ['ricemath-fluidfittings-', version{1}];
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    package = fullfile(stage, name);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab/src'), fullfile(package, 'gateway'));
    copyfile(fullfile(root, 'matlab/src/*.m'), inst);
    copyfile(fullfile(root, 'matlab/generated/+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(root, 'matlab/pkg/DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    generator = fullfile(root, 'tools/matlab/gen_mex.py');
    quoted = strrep(generator, '''', '''"''"''');
    [status, listed] = system(['python3 -I ''', quoted, ''' --list']);
    assert(status == 0, 'Cannot list the generated API');
    index = fopen(fullfile(package, 'INDEX'), 'w');
    assert(index >= 0, 'Cannot write package INDEX');
    close_index = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-fluidfittings >> Pipe fitting and meter functions\nCalculations\n');
    for entry = strsplit(strtrim(listed))
        fprintf(index, ' ricemath.fluidfittings.%s\n', entry{1});
    end
    clear close_index;
    archive = fullfile(out_dir, [name, '.tar.gz']);
    tar(archive, {name}, stage);
end

function reject_checkout(out_dir, root)
    % Reject staging or output paths within the source checkout.
    if strcmp(out_dir, root) || strncmp(out_dir, [root, filesep], numel(root) + 1)
        error('ricemath:package:location', 'Output must be outside the checkout');
    end
end
