function test_measured()
    % TEST_MEASURED Check scalar measured inputs against the reference table and the owner rules.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    table = fullfile(root, 'tests', 'data', 'uncertain_reference.tsv');
    lines = strsplit(strtrim(fileread(table)), '\n');
    names = struct('m', 'periods_per_year', 'per', 'per', 'when', 'when', 'life', 'life', ...
                   'period', 'period');
    checked = 0;
    for index = 1:numel(lines)
        if isempty(lines{index}) || lines{index}(1) == '#'
            continue
        end
        cells = strsplit(lines{index}, '\t', 'CollapseDelimiters', false);
        function_name = cells{1};
        values = str2double(strsplit(cells{3}, ','));
        spread = str2double(strsplit(cells{4}, ','));
        reference = str2double(strsplit(cells{5}, ','));
        expected = str2double(cells{6});
        fixed = struct();
        for pair = strsplit(cells{2}, ',')
            if ~isempty(pair{1})
                parts = strsplit(pair{1}, '=');
                fixed.(names.(parts{1})) = str2double(parts{2});
            end
        end
        [measured, plain, exact] = build(function_name, values, spread, fixed);
        result = ricemath.finitemath.(function_name)(measured{:});
        base = ricemath.finitemath.(function_name)(plain{:});
        assert(result.value == base, ['nominal bits differ: ' function_name]);
        assert(abs(result.std_dev - expected) <= 1e-9 * max(1, abs(expected)), function_name);
        near = abs(result.gradient - reference) <= 1e-9 * max(1, abs(reference));
        assert(all(near), function_name);
        none = ricemath.finitemath.(function_name)(exact{:});
        assert(none.std_dev == 0 && none.value == base, 'all-exact: zero deviation');
        checked = checked + 1;
    end
    assert(checked > 30, 'reference rows were not read');
end

function [measured, plain, exact] = build(name, values, spread, fixed)
    % BUILD Put the measured reals and the fixed integers in the order of the plain call.
    folder = fullfile(fileparts(mfilename('fullpath')), '..', 'generated', '+ricemath');
    text = fileread(fullfile(folder, '+finitemath', [name '.m']));
    header = regexp(text, '\((.*?)\)', 'tokens', 'once');
    arguments = strtrim(strsplit(header{1}, ','));
    measured = cell(1, numel(arguments));
    plain = measured;
    exact = measured;
    position = 0;
    for index = 1:numel(arguments)
        if isfield(fixed, arguments{index})
            measured{index} = fixed.(arguments{index});
            plain{index} = measured{index};
            exact{index} = measured{index};
        else
            position = position + 1;
            measured{index} = struct('value', values(position), 'std_dev', spread(position));
            plain{index} = values(position);
            exact{index} = struct('value', values(position), 'std_dev', 0);
        end
    end
end

%!test
%! test_measured();

%!test
%! % Plain calls keep their class, and a single input selects the single path.
%! plain = ricemath.finitemath.simple_interest(1000, 0.05, 2);
%! assert(isa(plain, 'double') && plain == 100);
%! item = struct('value', single(2), 'std_dev', 0.1);
%! result = ricemath.finitemath.simple_interest(single(1000), 0.05, item);
%! assert(isa(result.value, 'double') && abs(result.value - 100) < 1e-4);

%!test
%! % Correlated variance from the returned gradient: sum g(i) g(j) u(i) u(j) r(i,j).
%! r = ricemath.finitemath.simple_interest(struct('value', 1000, 'std_dev', 10), 0.05, ...
%!                                         struct('value', 2, 'std_dev', 0.1));
%! u = [10 0 0.1];
%! g = r.gradient;
%! identity = sum((g .* u) .^ 2);
%! assert(abs(sqrt(identity) - r.std_dev) <= 1e-12 * r.std_dev);
%! correlation = [1 0 0.5; 0 1 0; 0.5 0 1];
%! total = 0;
%! for i = 1:3
%!     for j = 1:3
%!         total = total + g(i) * g(j) * u(i) * u(j) * correlation(i, j);
%!     end
%! end
%! assert(total > identity);

%!error <struct array> ricemath.finitemath.simple_interest( ...
%!       repmat(struct('value', 1, 'std_dev', 1), 2, 1), 0.05, 2)
%!error <std_dev> ricemath.finitemath.simple_interest(struct('value', 1, 'std_dev', -1), 0.05, 2)
%!error <std_dev> ricemath.finitemath.simple_interest(struct('value', 1, 'std_dev', Inf), 0.05, 2)
%!error <std_dev> ricemath.finitemath.simple_interest(struct('value', 1, 'std_dev', NaN), 0.05, 2)
%!error <time> ricemath.finitemath.simple_interest(1, 0.05, struct('value', -2, 'std_dev', 0))
%!error <unavailable> ricemath.finitemath.declining_balance(1000, ...
%!       struct('value', 0, 'std_dev', 1), 5, 2)
%!error <real input> ricemath.finitemath.compound_amount(1, 0.05, ...
%!       struct('value', 12, 'std_dev', 0), 1)

%!test
%! % Near a limit the full result is returned with the near_limit warning naming the input.
%! lastwarn('');
%! result = ricemath.finitemath.simple_interest(1000, 0.05, struct('value', 1, 'std_dev', 1));
%! [message, identifier] = lastwarn();
%! assert(strcmp(identifier, 'ricemath:finitemath:near_limit'));
%! assert(~isempty(strfind(message, 'time')));
%! assert(result.value == 50 && isfinite(result.std_dev));
