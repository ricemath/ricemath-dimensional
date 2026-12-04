function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a host-specific Octave package entirely under out_dir.
    % Copyright (c) 2026 Kevin J. Rice
    repo = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if ~exist(mex_file, 'file')
        error('ricemath:package:mex', 'MEX file does not exist: %s', mex_file);
    end
    out_dir = output_path(out_dir);
    if strcmp(out_dir, repo) || strncmp(out_dir, [repo filesep()], numel(repo) + 1)
        error('ricemath:package:output', 'Package output must be outside the checkout');
    end
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    description = fileread(fullfile(repo, 'matlab/pkg/DESCRIPTION'));
    token = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    name = ['ricemath-dimensional-' strtrim(token{1})];
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    package = fullfile(stage, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    copyfile(fullfile(repo, 'matlab/src'), inst);
    copyfile(fullfile(repo, 'matlab/generated/+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_dimensional_mex.' mexext()]));
    copyfile(fullfile(repo, 'matlab/pkg/DESCRIPTION'), package);
    copyfile(fullfile(repo, 'LICENSE-MIT'), package);
    copyfile(fullfile(repo, 'LICENSE-APACHE'), package);
    copyfile(fullfile(repo, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    generator = fullfile(repo, 'tools/matlab/gen_mex.py');
    quoted = ['''' strrep(generator, '''', '''"''"''') ''''];
    [status, names] = system(['python3 -I ' quoted ' --list']);
    assert(status == 0, 'Cannot list public bindings');
    fid = fopen(fullfile(package, 'INDEX'), 'w');
    assert(fid >= 0, 'Cannot create package INDEX');
    close_index = onCleanup(@() fclose(fid));
    fprintf(fid, 'ricemath-dimensional >> Dimensional analysis\nPublic API\n');
    for entry = strsplit(strtrim(names))
        fprintf(fid, ' ricemath.dimensional.%s\n', entry{1});
    end
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, name, stage);
end

function target = output_path(target)
    % OUTPUT_PATH Resolve existing ancestors before creating any output folder.
    target = make_absolute_filename(target);
    tail = {};
    while ~exist(target, 'dir')
        [parent, name, extension] = fileparts(target);
        assert(~strcmp(parent, target), 'Cannot resolve output directory');
        tail = [{[name extension]} tail];
        target = parent;
    end
    target = fullfile(canonicalize_file_name(target), tail{:});
end
