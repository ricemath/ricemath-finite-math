function test_pkg()
    % TEST_PKG Install and call the archive with only its installed paths active.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    addpath(fullfile(root, 'matlab', 'pkg'));
    saved_path = path();
    [saved_prefix, saved_arch] = pkg('prefix');
    saved_list = pkg('local_list');
    temporary = tempname();
    mkdir(temporary);
    cleanup = onCleanup(@() restore_pkg(temporary, saved_path, saved_prefix, ...
                                       saved_arch, saved_list));
    archive = build_pkg(fullfile(temporary, 'build'), which('ricemath_finitemath_mex'));
    assert(exist(archive, 'file') == 2);
    pkg('prefix', fullfile(temporary, 'installed'), fullfile(temporary, 'arch'));
    pkg('local_list', fullfile(temporary, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fullfile(root, 'target', 'matlab'));
    clear ricemath_finitemath_mex ricemath_finitemath_call;
    pkg('load', 'ricemath-finitemath');
    loaded = which('ricemath_finitemath_mex');
    assert(strncmp(loaded, temporary, numel(temporary)), 'MEX must load from temporary prefix');
    assert(ricemath.finitemath.simple_interest(100, 0.05, 2) == 10);
    assert(isa(ricemath.finitemath.simple_interest(single(100), 0.05, 2), 'single'));
    pkg('unload', 'ricemath-finitemath');
    pkg('uninstall', '-local', 'ricemath-finitemath');
end

function restore_pkg(temporary, saved_path, prefix, arch, list)
    % RESTORE_PKG Restore package settings and remove only this test's temporary files.
    clear ricemath_finitemath_mex ricemath_finitemath_call;
    pkg('prefix', prefix, arch);
    pkg('local_list', list);
    path(saved_path);
    if exist(temporary, 'dir')
        rmdir(temporary, 's');
    end
end

%!test
%! test_pkg();
