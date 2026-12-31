function test_replay()
    % TEST_REPLAY Compare every public wrapper with native Rust bits and details.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_FINITE_MATH_RESULTS');
    assert(~isempty(path), 'RICEMATH_FINITE_MATH_RESULTS must name the native results file');
    lines = strsplit(strtrim(fileread(path)), '\n');
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    producer = fullfile(root, 'target', 'debug', 'examples', 'fixture_results');
    [status, text] = system(['"' producer '" --matlab']);
    assert(status == 0, 'Native fixture detail producer failed');
    native = strsplit(strtrim(text), '\n');
    assert(numel(native) == numel(lines), 'Native detail row count');
    counts = [0, 0];
    seen = {};
    differences = {};
    for line = 1:numel(lines) - 1
        f = regexp(lines{line}, '\t', 'split');
        d = regexp(native{line}, '\t', 'split');
        assert(numel(f) == 9 && strcmp(f{1}, 'R'), 'R columns');
        assert(isequal(f, d(1:9)), 'Native rows differ from supplied results');
        precision = find(strcmp(f{2}, {'f64', 'f32'}));
        assert(isscalar(precision), 'Unknown precision');
        counts(precision) = counts(precision) + 1;
        seen{end + 1} = f{3};
        try
            replay_row(f, d);
        catch err
            differences{end + 1} = sprintf('line %d %s: %s', line, f{3}, err.message);
        end
    end
    assert(strcmp(lines{end}, sprintf('END %d', sum(counts))), 'END row count');
    assert(isequal(counts, manifest_rows(root)), 'Fixture row counts');
    names = ricemath_finitemath_mex('functions');
    names(ismember(names, {'version', 'error_kind', 'status_name'})) = [];
    % Bonds, day counts, dated cash flows and LP have their own tests (test_bonds, test_dated).
    own = {'bond_price', 'bond_yield', 'bond_duration', 'zero_coupon_price', ...
           'zero_coupon_yield', 'day_count_factor', 'days_between', 'is_leap_year', ...
           'npv_dated', 'irr_dated', 'xnpv', ...
           'xnpv_with', 'xirr', 'xirr_all', 'xnpv_u', 'xirr_u', 'lp_solve', 'lp_solve_exact'};
    names = names(~ismember(names, own));
    assert(all(ismember(names, seen)), 'A bound function has no R line');
    fprintf('MATLAB replay: %d rows (f64 %d, f32 %d), %d differences\n', ...
            sum(counts), counts(1), counts(2), numel(differences));
    for index = 1:min(10, numel(differences))
        fprintf('%s\n', differences{index});
    end
    assert(isempty(differences), 'Native fixture replay differs');
end

function replay_row(f, d)
    % REPLAY_ROW Use public argument order and compare all set error fields.
    v = decode_words(f{6});
    name = f{3};
    vectors = {'npv', 'irr', 'mirr', 'add', 'multiply', 'power', 'determinant', ...
               'solve', 'inverse', 'is_row_stochastic', 'distribution_after', ...
               'stationary_distribution', 'fundamental_matrix', 'expected_steps', ...
               'absorption_probabilities', 'schedule'};
    if any(strcmp(name, vectors))
        args = shape_args(name, v);
    else
        args = num2cell(v);
    end
    timing = {'fv', 'pv', 'pmt', 'nper', 'rate', 'ipmt', 'ppmt', 'annuity_pv', ...
              'annuity_fv', 'perpetuity', 'sinking_fund_payment'};
    if any(strcmp(name, timing))
        args{end + 1} = str2double(f{5});
    end
    if strcmp(f{2}, 'f32')
        args = cellfun(@single, args, 'UniformOutput', false);
    end
    [actual, err] = feval(['ricemath.finitemath.' name], args{:});
    if strcmp(f{7}, '0')
        assert(isempty(err), 'Unexpected error');
        if strcmp(name, 'schedule')
            actual = actual(5 * (v(4) - 1) + (2:5));
        end
        expected = decode_words(f{8});
        assert(isequal(typecast(double(actual(:)), 'uint64'), ...
                       typecast(expected(:), 'uint64')), 'Result bits');
        return
    end
    assert(isempty(actual) && err.status == str2double(d{10}), 'Full status code');
    assert(ricemath.finitemath.error_kind(err.status) == str2double(f{7}), 'Error kind');
    assert(strcmp(ricemath.finitemath.status_name(str2double(f{7})), err.kind_name), ...
           'Status name');
    assert(strcmp(err.field, d{11}) && strcmp(err.reason, d{12}), 'Error text fields');
    assert(strcmp(err.message, d{19}), 'Rust Display text');
    fields = {'expected', 'found', 'index', 'expected_value', 'found_value'};
    for index = 1:5
        present = bitget(uint32(str2double(d{13})), index) ~= 0;
        assert(isfield(err, fields{index}) == present, 'Detail presence');
        if present
            expected = str2double(d{13 + index});
            if index > 3
                expected = decode_words(d{13 + index});
            end
            assert(isequal(err.(fields{index}), cast(expected, class(err.(fields{index})))));
        end
    end
end

function counts = manifest_rows(root)
    % Data-row counts [f64, f32] from tests/fixtures/MANIFEST, written by the generator.
    text = fileread(fullfile(root, 'tests', 'fixtures', 'MANIFEST'));
    names = {'finite.tsv', 'finite_f32.tsv'};
    counts = [0, 0];
    for k = 1:2
        tok = regexp(text, ['[0-9a-f]{64}  ([0-9]+)  tests/fixtures/', ...
                            regexptranslate('escape', names{k})], 'tokens', 'once');
        assert(~isempty(tok), 'MANIFEST row count');
        counts(k) = str2double(tok{1});
    end
end

function values = decode_words(text)
    % DECODE_WORDS Treat the absent sentinel separately from exact f64 words.
    if strcmp(text, '-')
        values = [];
        return
    end
    words = char(regexp(text, ',', 'split'));
    assert(size(words, 2) == 16 && all(all(isstrprop(words, 'xdigit'))), 'Invalid bits');
    values = hex2num(words);
end

function args = shape_args(name, v)
    % SHAPE_ARGS Split the Rust runner's flat input into scalar and vector arguments.
    n = v(1);
    switch name
        case 'schedule'
            args = {v(1), v(2), v(3)};
        case 'npv'
            args = {v(1), v(2:end)};
        case 'irr'
            args = {v};
        case 'mirr'
            args = {v(3:end), v(1), v(2)};
        case 'add'
            count = n * v(2);
            args = {n, v(2), v(3:2 + count), v(3 + count:end)};
        case 'multiply'
            count = n * v(2);
            args = {n, v(2), v(3), v(4:3 + count), v(4 + count:end)};
        case 'power'
            args = {n, v(3:end), v(2)};
        case {'solve', 'distribution_after'}
            offset = 1 + strcmp(name, 'distribution_after');
            args = {n, v(offset + 1:offset + n * n), v(offset + n * n + 1:end)};
            if offset == 2
                args{end + 1} = v(2);
            end
        case 'absorption_probabilities'
            args = {n, v(2), v(3:2 + n * n), v(3 + n * n:end)};
        case 'is_row_stochastic'
            args = {n, v(3:end), v(2)};
        otherwise
            args = {n, v(2:end)};
    end
end

%!test
%! test_replay();

%!test
%! saved = getenv('RICEMATH_FINITE_MATH_RESULTS');
%! unwind_protect
%!     setenv('RICEMATH_FINITE_MATH_RESULTS', '');
%!     try
%!         test_replay();
%!         error('test:missing_error', 'Expected missing environment variable');
%!     catch err
%!         assert(~isempty(strfind(err.message, 'RICEMATH_FINITE_MATH_RESULTS')));
%!     end
%! unwind_protect_cleanup
%!     setenv('RICEMATH_FINITE_MATH_RESULTS', saved);
%! end_unwind_protect
