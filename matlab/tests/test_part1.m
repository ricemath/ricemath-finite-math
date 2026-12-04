function test_part1()
    % TEST_PART1 Compare three modules with native Rust and check the gateway contract.
    % Copyright (c) 2026 Kevin J. Rice
    % Expected bits come from one Rust fixture_results run supplied by the gate.
    text = fileread(getenv('RICEMATH_FINITE_MATH_RESULTS'));
    lines = strsplit(strtrim(text), '\n');
    names = {'fv', 'simple_interest', 'straight_line'};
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
                words = strsplit(fields{6}, ',');
                args = cellfun(@decode_bits, words, 'UniformOutput', false);
                expected = decode_bits(fields{8});
                if strcmp(kind{1}, 'f32')
                    args = cellfun(@single, args, 'UniformOutput', false);
                    expected = single(expected);
                end
                if strcmp(name{1}, 'fv')
                    args{end + 1} = str2double(fields{5});
                end
                actual = feval(['ricemath.finitemath.' name{1}], args{:});
                assert(strcmp(class(actual), class(expected)));
                assert(isequal(typecast(actual, 'uint8'), typecast(expected, 'uint8')));
                checked = true;
                break
            end
            assert(checked);
        end
    end
    actual = ricemath.finitemath.simple_interest([100; 200], [0.01, 0.02, 0.03], 2);
    assert(isequal(size(actual), [2, 3]));
    assert(isequal(actual, [2, 4, 6; 4, 8, 12]));
    try
        ricemath.finitemath.fv(-1, 2, 3, 4, 0);
        error('test:missing_error', 'Expected invalid_input');
    catch err
        assert(strcmp(err.identifier, 'ricemath:finitemath:invalid_input'));
        assert(~isempty(strfind(err.message, 'rate')));
    end
    manifest = fileread('Cargo.toml');
    version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(ricemath.finitemath.version(), version{1}));
    [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0);
    names = strsplit(strtrim(listed));
    assert(isequal(sort(names(:)), sort(ricemath_finitemath_mex('functions'))));
    for name = names
        assert(exist(fullfile('matlab/generated/+ricemath/+finitemath', ...
                              [name{1} '.m']), 'file') == 2);
    end
end

function value = decode_bits(word)
    % DECODE_BITS Decode the hexadecimal f64 bits emitted by Rust without rounding.
    % Copyright (c) 2026 Kevin J. Rice
    bits = bitor(bitshift(uint64(hex2dec(word(1:8))), 32), uint64(hex2dec(word(9:16))));
    value = typecast(bits, 'double');
end

%!test
%! test_part1();

%!test
%! assert(isempty(ricemath.finitemath.simple_interest([], 0.1, 2)));
%! value = ricemath.finitemath.simple_interest(single([100; 200]), 0.01, [1, 2]);
%! assert(isa(value, 'single') && isequal(size(value), [2, 2]));
%! assert(isequal(value, single([1, 2; 2, 4])));
%! for invalid = {-1, 1.5, NaN, Inf, 2^32}
%!     try
%!         ricemath.finitemath.straight_line(100, 0, invalid{1});
%!         error('test:missing_error', 'Expected invalid_input');
%!     catch err
%!         assert(strcmp(err.identifier, 'ricemath:finitemath:invalid_input'));
%!     end
%! end

%!test
%! % Incompatible dimensions must use the same identifier as other invalid inputs.
%! try
%!     ricemath.finitemath.simple_interest(ones(2, 2), ones(3, 1), 2);
%!     error('test:missing_error', 'Expected invalid_input');
%! catch err
%!     assert(strcmp(err.identifier, 'ricemath:finitemath:invalid_input'));
%! end
