function test_errors()
    % TEST_ERRORS Preserve C error details in both public wrapper output forms.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath.finitemath.fv(-1, 2, 3, 4, 0);
    assert(isempty(result));
    assert(err.status == 257);
    assert(strcmp(err.kind_name, 'invalid_input'));
    assert(strcmp(err.field, 'rate'));
    assert(strcmp(err.reason, 'must be greater than -1'));
    assert(strcmp(err.message, 'invalid input rate: must be greater than -1'));
    try
        ricemath.finitemath.fv(-1, 2, 3, 4, 0);
        error('test:missing_error', 'Expected invalid_input');
    catch thrown
        assert(strcmp(thrown.identifier, 'ricemath:finitemath:invalid_input'));
        assert(strcmp(thrown.message, err.message));
    end
end

%!test
%! test_errors();
