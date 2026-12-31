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

%!test
%! % Given catalog dispatch, both output forms preserve its complete result.
%! names = ricemath_finitemath_mex('functions');
%! [with_error, err] = ricemath_finitemath_mex('functions');
%! assert(isequal(names, with_error) && isempty(err));
%! assert(numel(names) == 63 && numel(unique(names)) == 63);
%! assert(any(strcmp(names, 'version')));
%! [version, err] = ricemath_finitemath_mex('version');
%! assert(strcmp(version, ricemath.finitemath.version()) && isempty(err));
%! % Given no requested output, gateway-owned arrays are released safely.
%! ricemath_finitemath_mex('functions');
%! ricemath_finitemath_mex('version');
%! ricemath.finitemath.fv(0, 2, 3, 4, 0);

%!test
%! % Given C statuses, when helpers run, then kind extraction and names match the ABI.
%! kinds = {'ok', 'invalid_input', 'length_mismatch', 'singular', 'no_value', ...
%!          'no_solution', 'null_pointer', 'panic', 'unknown_error'};
%! for kind = 0:numel(kinds) - 1
%!     assert(ricemath.finitemath.error_kind(kind + 512) == kind);
%!     assert(strcmp(ricemath.finitemath.status_name(kind), kinds{kind + 1}));
%! end
%! assert(ricemath.finitemath.error_kind(-1) == 255);
%! assert(strcmp(ricemath.finitemath.status_name(-1), 'unknown'));
%! assert(strcmp(ricemath.finitemath.status_name(257), 'unknown'));
%! [kind, err] = ricemath.finitemath.error_kind(single(513));
%! assert(kind == 1 && isa(kind, 'double') && isempty(err));
%! [name, err] = ricemath.finitemath.status_name(single(1));
%! assert(strcmp(name, 'invalid_input') && isempty(err));
%! assert(ricemath.finitemath.error_kind(int32(513)) == 1);
%! assert(strcmp(ricemath.finitemath.status_name(uint8(1)), 'invalid_input'));
%! assert(ricemath.finitemath.error_kind(-2^31) == 0);
%! assert(ricemath.finitemath.error_kind(2^31 - 1) == 255);
%! ricemath.finitemath.error_kind(0);
%! ricemath.finitemath.status_name(0);

%!test
%! % Given invalid helper inputs, when called, then the gateway rejects them.
%! helpers = {'error_kind', 'status_name'};
%! invalid = {[], [1, 2], NaN, Inf, 0.5, 2^31, -2^31 - 1, 1i, sparse(1), '1'};
%! for helper = helpers
%!     for input = invalid
%!         try
%!             feval(['ricemath.finitemath.' helper{1}], input{1});
%!             error('test:missing_error', 'Expected invalid status input');
%!         catch err
%!             assert(strcmp(err.identifier, 'ricemath:finitemath:invalid_input'));
%!         end
%!     end
%! end
