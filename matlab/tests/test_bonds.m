function test_bonds()
    % TEST_BONDS Replay the bond and day count fixtures and check one invalid input each.
    % Copyright (c) 2026 Kevin J. Rice
    root = fullfile(fileparts(mfilename('fullpath')), '..', '..', 'tests', 'fixtures');
    worst_price = replay_bonds(root);
    assert(worst_price <= 16);
    pairs = replay_pairs(root);
    assert(pairs > 1000);
    assert(ricemath.finitemath.is_leap_year(2024) == 1);
    assert(ricemath.finitemath.is_leap_year(1900) == 0);
    assert(ricemath.finitemath.is_leap_year(-4) == 1);
    got = ricemath.finitemath.day_count_factor(2024, 1, 1, 2024, 7, 1, 3, 2024, 1, 1, 0);
    assert(abs(got(1) - 182 / 365) <= 4 * eps && got(2) == 182 && got(3) == 365);
    % One invalid input for each function: the caller gets the kind of the C library.
    bad = {@() ricemath.finitemath.bond_price(100, 0.05, 0, 1, 100, 1, 0), ...
           @() ricemath.finitemath.bond_yield(100, 100, 0.05, 0, 1, 100, 1), ...
           @() ricemath.finitemath.bond_duration(100, 0.05, 0, 1, 100, 1, 0), ...
           @() ricemath.finitemath.zero_coupon_price(1000, 0.01, 0, 1), ...
           @() ricemath.finitemath.zero_coupon_yield(900, 1000, 0, 1), ...
           @() ricemath.finitemath.days_between(2024, 2, 30, 2024, 3, 1), ...
           @() ricemath.finitemath.day_count_factor(2024, 13, 1, 2024, 3, 1, 0, 2024, 1, 1, 0)};
    try
        ricemath.finitemath.is_leap_year(2024.5);
        error('test:missing_error', 'Expected an error for a year with a fraction');
    catch thrown
        assert(strcmp(thrown.identifier, 'ricemath:finitemath:invalid_input'));
    end
    for index = 1:numel(bad)
        [result, err] = bad{index}();
        assert(isempty(result) && strcmp(err.kind_name, 'invalid_input'));
        try
            bad{index}();
            error('test:missing_error', 'Expected a C error');
        catch thrown
            assert(strcmp(thrown.identifier, 'ricemath:finitemath:invalid_input'));
        end
    end
end

function worst = replay_bonds(root)
    % REPLAY_BONDS Return the worst error of the bond rows, in units of eps.
    worst = 0;
    prices = 0;
    lines = strsplit(fileread(fullfile(root, 'bonds.tsv')), "\n");
    for index = 1:numel(lines)
        fields = strsplit(lines{index}, "\t");
        if numel(fields) < 2 || strcmp(fields{1}(1), '#')
            continue
        end
        v = str2double(fields(2:end));
        switch fields{1}
            case 'price'
                worst = max(worst, price_error(v));
                prices = prices + 1;
            case 'yield'
                worst = max(worst, yield_error(v));
            case 'zero'
                worst = max(worst, zero_error(v));
        end
    end
    assert(prices > 150);
end

function worst = price_error(v)
    % PRICE_ERROR Compare bond_price and bond_duration with one row.
    got = ricemath.finitemath.bond_price(v(1), v(2), v(3), v(4), v(5), v(6), v(7));
    want = v(8:10);
    worst = max(abs(got(:)' - want) ./ max(abs(want), 1e-300)) / eps;
    got = ricemath.finitemath.bond_duration(v(1), v(2), v(3), v(4), v(5), v(6), v(7));
    want = v(11:14);
    worst = max(worst, max(abs(got(:)' - want) ./ max(abs(want), 1e-300)) / eps / 16);
end

function worst = yield_error(v)
    % YIELD_ERROR Compare bond_yield with one row, scaled by the duration.
    got = ricemath.finitemath.bond_yield(v(7), v(1), v(2), v(3), v(4), v(5), v(6));
    dur = ricemath.finitemath.bond_duration(v(1), v(2), v(3), v(4), v(5), v(6), v(8));
    worst = abs(got - v(8)) / (eps * (abs(v(8)) + 1 / dur(2)));
end

function worst = zero_error(v)
    % ZERO_ERROR Compare the zero coupon price and yield with one row.
    got = ricemath.finitemath.zero_coupon_price(v(1), v(4), v(2), v(3));
    worst = abs(got - v(5)) / abs(v(5)) / eps;
    got = ricemath.finitemath.zero_coupon_yield(v(5), v(1), v(2), v(3));
    worst = max(worst, abs(got - v(6)) / (eps * (abs(v(6)) + 1 / v(3))));
end

function pairs = replay_pairs(root)
    % REPLAY_PAIRS Check days_between with every pair row; return the row count.
    pairs = 0;
    lines = strsplit(fileread(fullfile(root, 'daycount.tsv')), "\n");
    for index = 1:numel(lines)
        fields = strsplit(lines{index}, "\t");
        if numel(fields) < 8 || ~strcmp(fields{1}, 'pair')
            continue
        end
        v = str2double(fields(2:8));
        assert(ricemath.finitemath.days_between(v(1), v(2), v(3), v(4), v(5), v(6)) == v(7));
        pairs = pairs + 1;
    end
end

%!test
%! test_bonds();
