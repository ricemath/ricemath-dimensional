function test_pkg()
    % TEST_PKG Install and exercise an archive using only temporary package state.
    % Copyright (c) 2026 Kevin J. Rice
    root = tempname();
    mkdir(root);
    old_path = path();
    [old_prefix, old_arch] = pkg('prefix');
    old_list = pkg('local_list');
    cleanup = onCleanup(@() restore_package(root, old_path, old_prefix, old_arch, old_list));
    addpath(fullfile(pwd(), 'matlab/pkg'));
    mex_file = which('ricemath_dimensional_mex');
    archive = build_pkg(fullfile(root, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(root, 'install'), fullfile(root, 'arch'));
    pkg('local_list', fullfile(root, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
           fileparts(mex_file));
    clear ricemath_dimensional_mex ricemath_dimensional_call;
    pkg('load', 'ricemath-dimensional');
    installed_mex = which('ricemath_dimensional_mex');
    assert(strncmp(installed_mex, root, numel(root)), 'MEX must come from temporary prefix');
    installed_call = which('ricemath_dimensional_call');
    assert(strncmp(installed_call, root, numel(root)), 'Helper must come from temporary prefix');
    assert(ricemath.dimensional.reynolds(2, 3, 4, 2), 12);
    assert(isa(ricemath.dimensional.mach(single(6), 2), 'single'));
    pkg('unload', 'ricemath-dimensional');
    pkg('uninstall', '-local', 'ricemath-dimensional');
    assert(isempty(pkg('list')));
    clear cleanup;
    assert(exist(root, 'dir'), 0);
    assert(path(), old_path);
end

function restore_package(root, old_path, old_prefix, old_arch, old_list)
    % RESTORE_PACKAGE Restore the session and remove only this test's temporary tree.
    clear ricemath_dimensional_mex ricemath_dimensional_call;
    path(old_path);
    pkg('prefix', old_prefix, old_arch);
    if exist(old_list, 'file')
        pkg('local_list', old_list);
    else
        clear pkg;
        pkg('prefix', old_prefix, old_arch);
    end
    if exist(root, 'dir')
        rmdir(root, 's');
    end
end

%!test
%! % Given a built MEX, when installed locally, then the isolated package works and cleans up.
%! test_pkg();
