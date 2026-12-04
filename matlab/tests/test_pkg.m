function test_pkg(temporary)
    % TEST_PKG Install and call the archive with only its installed paths active.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    addpath(fullfile(root, 'matlab', 'pkg'));
    if nargin == 0
        temporary = tempname();
        mkdir(temporary);
        cleanup = onCleanup(@() rmdir(temporary, 's'));
        expression = sprintf('addpath(''%s''); test_pkg(''%s'');', ...
                             strrep(fileparts(mfilename('fullpath')), '''', ''''''), ...
                             strrep(temporary, '''', ''''''));
        command = ['env XDG_CONFIG_HOME=' shell_quote(fullfile(temporary, 'config')) ...
                   ' XDG_DATA_HOME=' shell_quote(fullfile(temporary, 'data')) ...
                   ' octave --no-gui --no-window-system --norc --quiet --eval ' ...
                   shell_quote(expression)];
        [status, output] = system(command);
        assert(status == 0, output);
        return
    end
    addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fullfile(root, 'target', 'matlab'));
    archive = build_pkg(fullfile(temporary, 'build'), which('ricemath_finitemath_mex'));
    assert(exist(archive, 'file') == 2);
    check_archive(archive, temporary, root);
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

function check_archive(archive, temporary, root)
    % CHECK_ARCHIVE Verify metadata, inventory, licences and source-tree rejection.
    unpacked = fullfile(temporary, 'unpacked');
    mkdir(unpacked);
    untar(archive, unpacked);
    manifest = fileread(fullfile(root, 'Cargo.toml'));
    version = regexp(manifest, 'version = "([^"\n]+)"', 'tokens', 'once');
    package = fullfile(unpacked, ['ricemath-finitemath-' version{1}]);
    description = fileread(fullfile(package, 'DESCRIPTION'));
    assert(~isempty(strfind(description, ['Version: ' version{1}])));
    assert(~isempty(strfind(description, 'Depends: octave (>= 8.0.0)')));
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(strcmp(fileread(fullfile(package, license{1})), ...
                      fileread(fullfile(root, license{1}))));
    end
    index = fileread(fullfile(package, 'INDEX'));
    for name = ricemath_finitemath_mex('functions')'
        assert(~isempty(strfind(index, ['ricemath.finitemath.' name{1}])));
    end
    assert(exist(fullfile(package, 'inst', 'ricemath_finitemath_call.m'), 'file') == 2);
    assert(numel(dir(fullfile(temporary, 'build'))) == 3, 'Staging must be removed');
    forbidden = fullfile(root, 'matlab', 'pkg', 'must-not-be-created');
    assert(~exist(forbidden, 'dir'));
    try
        build_pkg(forbidden, which('ricemath_finitemath_mex'));
        error('test:missing_error', 'Expected source-tree rejection');
    catch err
        assert(strcmp(err.identifier, 'ricemath:package:output'));
    end
    assert(~exist(forbidden, 'dir'), 'Rejected builds must not create a directory');
end

function quoted = shell_quote(value)
    % SHELL_QUOTE Protect temporary paths and child-process expressions.
    quoted = ['''' strrep(value, '''', '''"''"''') ''''];
end

%!test
%! test_pkg();
