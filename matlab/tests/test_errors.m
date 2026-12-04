function test_errors()
    % TEST_ERRORS Preserve each fixture error kind in both output forms.
    % Copyright (c) 2026 Kevin J. Rice
    calls = {@() ricemath.finitemath.fv(-1, 2, 3, 4, 0), ...
             @() ricemath.finitemath.perpetuity(0, 1, 0), ...
             @() ricemath.finitemath.irr([1, 2]), ...
             @() ricemath.finitemath.inverse(2, [1, 1, 1, 1]), ...
             @() ricemath.finitemath.inverse(2, [1, 2, 3])};
    kinds = {'invalid_input', 'no_value', 'no_solution', 'singular', 'length_mismatch'};
    for index = 1:numel(calls)
        [result, err] = calls{index}();
        assert(isempty(result));
        assert(strcmp(err.kind_name, kinds{index}));
        assert(isfield(err, 'field') && isfield(err, 'reason'));
        assert(~isfield(err, 'index') && ~isfield(err, 'found_value'));
        try
            calls{index}();
            error('test:missing_error', 'Expected a C error');
        catch thrown
            assert(strcmp(thrown.identifier, ['ricemath:finitemath:' kinds{index}]));
            assert(strcmp(thrown.message, err.message));
        end
    end
    [result, err] = ricemath.finitemath.fv(-1, 2, 3, 4, 0);
    assert(isempty(result) && err.status == 257);
    assert(strcmp(err.field, 'rate'));
    assert(strcmp(err.reason, 'must be finite and greater than -1'));
    assert(strcmp(err.message, 'invalid input rate: must be finite and greater than -1'));
    [result, err] = ricemath.finitemath.fv(0, 2, 3, 4, 9);
    assert(isempty(result) && err.status == 1281 && strcmp(err.field, 'when'));
    assert(strcmp(err.reason, 'must be 0 (end) or 1 (begin)'));
    [result, err] = ricemath.finitemath.fv(0, 2, 3, 4, 0);
    assert(result == -10 && isempty(err));
    [result, err] = ricemath.finitemath.fv([0, -1], 2, 3, 4, 0);
    assert(isempty(result) && err.status == 257);
end

%!test
%! test_errors();
