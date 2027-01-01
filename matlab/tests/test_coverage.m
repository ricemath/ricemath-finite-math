function test_coverage()
    % TEST_COVERAGE Fail when a function of the C header is not in the MEX table.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    header = fileread(fullfile(root, 'capi', 'include', 'ricemath_finite_math.h'));
    found = regexp(header, 'int32_t rm_finite_(\w+)\(', 'tokens');
    bound = ricemath_finitemath_mex('functions');
    % Each exception has a reason: lp_solve_steps takes a callback;
    % the four whole-task functions give a record of several results;
    % the single functions that they join are here.
    % The page docs/matlab.md names the same reasons.
    exceptions = {'lp_solve_steps', 'loan_summary', 'loan_compare', ...
                  'extra_payment_effect', 'savings_goal'};
    for index = 1:numel(found)
        name = found{index}{1};
        if ~isempty(regexp(name, '_(f32|ratio|i64|propagate|propagate_f32)$', 'once'))
            continue
        end
        if any(strcmp(name, exceptions))
            continue
        end
        assert(any(strcmp(name, bound)), ['MATLAB: the C function is not in the folder: ' name]);
    end
end

%!test
%! test_coverage();

%!test
%! % Given the seven reviewed gaps, registered exclusions and wrappers close only those names.
%! root = fileparts(fileparts(fileparts(which('test_coverage'))));
%! gaps = strsplit(fileread(fullfile(root, 'tools', 'language_gaps', 'matlab.txt')), '\n');
%! excluded = {'extra_payment_effect', 'loan_compare', 'loan_summary', ...
%!             'lp_solve_steps', 'savings_goal'};
%! helpers = {'error_kind', 'status_name'};
%! for name = [excluded, helpers]
%!     assert(~any(strcmp(['finite_' name{1}], gaps)), ['Unresolved gap: ' name{1}]);
%! end
%! coverage = fileread(fullfile(root, 'docs', 'language-coverage.md'));
%! for name = excluded
%!     assert(~isempty(strfind(coverage, ['| matlab | finite_' name{1} ' | '])), ...
%!            ['No registered exclusion: ' name{1}]);
%! end
%! for name = helpers
%!     assert(exist(fullfile(root, 'matlab', 'generated', '+ricemath', ...
%!                           '+finitemath', [name{1} '.m']), 'file') == 2);
%! end
