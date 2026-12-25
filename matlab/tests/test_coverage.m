function test_coverage()
    % TEST_COVERAGE Fail when a function of the C header is not in the MEX table.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    header = fileread(fullfile(root, 'capi', 'include', 'ricemath_finite_math.h'));
    found = regexp(header, 'int32_t rm_finite_(\w+)\(', 'tokens');
    bound = ricemath_finitemath_mex('functions');
    % Each exception has a reason; the page docs/matlab.md names the same reasons.
    exceptions = {'lp_solve', 'lp_solve_exact', 'lp_solve_steps', 'npv_dated', 'irr_dated', ...
                  'xnpv', 'xnpv_with', 'xnpv_u', 'xirr', 'xirr_all', 'xirr_u', 'error_kind'};
    for index = 1:numel(found)
        name = found{index}{1};
        if ~isempty(regexp(name, '_(f32|propagate|propagate_f32)$', 'once'))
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
