function test_shapes()
    % TEST_SHAPES Compare every slice wrapper with the native Rust result bits.
    % Copyright (c) 2026 Kevin J. Rice
    % Expected bits come from one Rust fixture_results run supplied by the gate.
    lines = strsplit(strtrim(fileread(getenv('RICEMATH_FINITE_MATH_RESULTS'))), '\n');
    names = {'npv', 'irr', 'mirr', 'determinant', 'solve', 'inverse', ...
             'fundamental_matrix', 'expected_steps', 'absorption_probabilities', ...
             'is_row_stochastic', 'distribution_after', 'stationary_distribution', ...
             'add', 'multiply', 'power', 'schedule'};
    for kind = {'f64', 'f32'}
        for name = names
            prefix = sprintf('R\t%s\t%s\t', kind{1}, name{1});
            rows = lines(strncmp(lines, prefix, length(prefix)));
            checked = false;
            for row = rows
                fields = strsplit(row{1}, '\t');
                if ~strcmp(fields{7}, '0')
                    continue
                end
                values = decode_words(fields{6});
                args = shape_args(name{1}, values);
                expected = decode_words(fields{8});
                if strcmp(kind{1}, 'f32')
                    args = cellfun(@single, args, 'UniformOutput', false);
                    expected = single(expected);
                end
                % Alternate row and column inputs; both denote the same C slice.
                if checked
                    args = cellfun(@transpose, args, 'UniformOutput', false);
                end
                actual = feval(['ricemath.finitemath.' name{1}], args{:});
                if strcmp(name{1}, 'schedule')
                    assert(isequal(size(actual), [5 * values(2), 1]));
                    actual = actual(5 * (values(4) - 1) + (2:5));
                end
                assert(isequal(size(actual), size(expected)));
                assert(strcmp(class(actual), class(expected)));
                assert(isequal(typecast(actual(:), 'uint8'), typecast(expected(:), 'uint8')));
                if ~checked && ~strcmp(name{1}, 'schedule')
                    bad_length(name{1}, args);
                end
                checked = true;
            end
            assert(checked);
        end
    end
end

function bad_length(name, args)
    % BAD_LENGTH Reject a truncated slice before the C boundary can read it.
    index = 2;
    switch name
        case {'irr', 'mirr'}
            index = 1;
        case 'add'
            index = 3;
        case 'multiply'
            index = 4;
        case 'absorption_probabilities'
            index = 3;
    end
    args{index} = args{index}(1:end - 1);
    expected = 'ricemath:finitemath:length_mismatch';
    if any(strcmp(name, {'npv', 'irr', 'mirr'}))
        args{index} = [];
        expected = 'ricemath:finitemath:invalid_input';
    end
    try
        feval(['ricemath.finitemath.' name], args{:});
        error('test:missing_error', 'Expected a length error');
    catch err
        assert(strcmp(err.identifier, expected));
    end
end

function values = decode_words(text)
    % DECODE_WORDS Read the f64 representation emitted by the Rust runner.
    words = strsplit(text, ',');
    values = zeros(numel(words), 1);
    for index = 1:numel(words)
        word = words{index};
        bits = bitor(bitshift(uint64(hex2dec(word(1:8))), 32), uint64(hex2dec(word(9:16))));
        values(index) = typecast(bits, 'double');
    end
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
%! test_shapes();

%!test
%! try
%!     ricemath.finitemath.add(2, 2, [1, 2, 3], [1, 2, 3, 4]);
%!     error('test:missing_error', 'Expected length_mismatch');
%! catch err
%!     assert(strcmp(err.identifier, 'ricemath:finitemath:length_mismatch'));
%! end

%!test
%! % Scalar dimensions are checked before casts or buffer allocation.
%! for dimension = {-1, 1.5, NaN, Inf, 2^53, 2^32}
%!     try
%!         ricemath.finitemath.inverse(dimension{1}, []);
%!         error('test:missing_error', 'Expected invalid_input');
%!     catch err
%!         assert(strcmp(err.identifier, 'ricemath:finitemath:invalid_input'));
%!     end
%! end

%!test
%! for values = {[], zeros(2, 2), sparse(1), 1i}
%!     try
%!         ricemath.finitemath.npv(0, values{1});
%!         error('test:missing_error', 'Expected invalid_input');
%!     catch err
%!         assert(strcmp(err.identifier, 'ricemath:finitemath:invalid_input'));
%!     end
%! end
%! result = ricemath.finitemath.multiply(1, 2, 1, single([2, 3]), [4; 5]);
%! assert(isa(result, 'single') && isequal(result, single(23)));
%! assert(isequal(ricemath.finitemath.power(2, [1, 2, 3, 4], 0), [1; 0; 0; 1]));
