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

function quoted = shell_quote(value)
    % SHELL_QUOTE Protect temporary paths and child-process expressions.
    quoted = ['''' strrep(value, '''', '''"''"''') ''''];
end

%!test
%! test_pkg();
