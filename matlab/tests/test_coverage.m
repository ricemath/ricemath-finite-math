function test_coverage()
    % TEST_COVERAGE Fail when a function of the C header is not in the MEX table.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    header = fileread(fullfile(root, 'capi', 'include', 'ricemath_finite_math.h'));
    found = regexp(header, 'int32_t rm_finite_(\w+)\(', 'tokens');
    bound = ricemath_finitemath_mex('functions');
    % Each exception has a reason: lp_solve_steps takes a callback; error_kind is no calculation;
    % the four whole-task functions give a record of several results;
    % the single functions that they join are here.
    % The page docs/matlab.md names the same reasons.
    exceptions = {'lp_solve_steps', 'error_kind', 'loan_summary', 'loan_compare', ...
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
