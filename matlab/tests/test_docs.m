function test_docs()
    % TEST_DOCS Keep the published script, output and API inventory synchronized.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    document = fileread(fullfile(root, 'docs', 'matlab.md'));
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    block = regexp(document, '```matlab\n([^`]+)```', 'tokens');
    assert(any(cellfun(@(item) strcmp(item{1}, script), block)), ...
           'docs/matlab.md: MATLAB example differs from script');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    expected = regexp(document, [marker '\s*```text\n([^`]+)```'], 'tokens', 'once');
    assert(~isempty(expected), 'docs/matlab.md: missing expected output');
    actual = evalc('run(fullfile(root, ''matlab'', ''examples'', ''example.m''))');
    compare_lines(expected{1}, actual);
    [status, listed] = system(['python3 -I "' fullfile(root, 'tools', ...
                                                     'matlab', 'gen_mex.py') '" --list']);
    assert(status == 0);
    for name = strsplit(strtrim(listed))
        assert(~isempty(strfind(document, ['`ricemath.finitemath.' name{1} '('])), ...
               ['docs/matlab.md: missing function ' name{1}]);
    end
end

function compare_lines(expected, actual)
    % COMPARE_LINES Report the exact output line that needs attention.
    wanted = strsplit(expected, '\n', 'CollapseDelimiters', false);
    found = strsplit(actual, '\n', 'CollapseDelimiters', false);
    for line = 1:max(numel(wanted), numel(found))
        assert(line <= numel(wanted) && line <= numel(found), ...
               sprintf('docs/matlab.md: output line %d is missing or extra', line));
        assert(strcmp(wanted{line}, found{line}), ...
               sprintf('docs/matlab.md: output line %d differs: expected "%s", got "%s"', ...
                       line, wanted{line}, found{line}));
    end
end

%!test
%! test_docs();
