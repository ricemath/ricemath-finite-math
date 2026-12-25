function test_dated()
    % TEST_DATED Replay tests/fixtures/dated.tsv and check one invalid input per function.
    % Copyright (c) 2026 Kevin J. Rice
    root = fullfile(fileparts(mfilename('fullpath')), '..', '..', 'tests', 'fixtures');
    lines = strsplit(fileread(fullfile(root, 'dated.tsv')), "\n");
    counts = struct('xnpv', 0, 'xirr', 0, 'roots', 0);
    worst = 0;
    for index = 1:numel(lines)
        fields = strsplit(lines{index}, "\t");
        if numel(fields) < 3 || strcmp(fields{1}(1), '#')
            continue
        end
        v = str2double(fields(2:end));
        switch fields{1}
            case 'xnpv'
                worst = max(worst, xnpv_error(v));
                counts.xnpv = counts.xnpv + 1;
            case 'xirr'
                worst = max(worst, xirr_error(v));
                counts.xirr = counts.xirr + 1;
            case 'roots'
                roots_check(v);
                counts.roots = counts.roots + 1;
        end
    end
    assert(counts.xnpv >= 20 && counts.xirr >= 15 && counts.roots >= 1);
    assert(worst <= 64);
    invalid_inputs();
    lp_checks();
end

function worst = xnpv_error(v)
    % XNPV_ERROR Compare xnpv, xnpv_with, npv_dated and xnpv_u with one row.
    k = v(2);
    amounts = v(3:2 + k);
    days = v(3 + k:2 + 2 * k);
    want = v(3 + 2 * k:end);
    got = ricemath.finitemath.xnpv(v(1), amounts, days);
    worst = abs(got - want(1)) / (want(2) * eps);
    got = ricemath.finitemath.xnpv_with(v(1), amounts, days, 365);
    worst = max(worst, abs(got - want(1)) / (want(2) * eps));
    got = ricemath.finitemath.npv_dated(v(1), amounts, days / 365);
    worst = max(worst, abs(got - want(1)) / (want(2) * eps));
    got = ricemath.finitemath.xnpv_u(v(1), 0, amounts, zeros(1, k), days);
    assert(got(1) == ricemath.finitemath.xnpv(v(1), amounts, days) && got(2) == 0);
end

function worst = xirr_error(v)
    % XIRR_ERROR Compare xirr, irr_dated and xirr_u with one row.
    k = v(1);
    amounts = v(2:1 + k);
    days = v(2 + k:1 + 2 * k);
    want = v(2 + 2 * k:end);
    x = 1 + want(1);
    allowed = max(eps * want(2) / abs(want(3)) * x, eps * x);
    got = ricemath.finitemath.xirr(amounts, days, 0.1);
    worst = abs(got - want(1)) / allowed;
    got = ricemath.finitemath.irr_dated(amounts, days / 365);
    assert(abs(got - want(1)) <= 64 * allowed);
    got = ricemath.finitemath.xirr_u(amounts, zeros(1, k), days, 0.1);
    assert(abs(got(1) - want(1)) <= 64 * allowed && got(2) == 0);
end

function roots_check(v)
    % ROOTS_CHECK Compare xirr_all with one roots row.
    k = v(1);
    amounts = v(2:1 + k);
    days = v(2 + k:1 + 2 * k);
    want = v(2 + 2 * k:end);
    got = ricemath.finitemath.xirr_all(amounts, days, want(1), want(2));
    assert(numel(got) == want(3));
    assert(all(abs(got(:)' - want(4:end)) <= 1e-13));
end

function invalid_inputs()
    % INVALID_INPUTS One invalid input for each function: the caller gets the C error kind.
    bad = {@() ricemath.finitemath.xnpv(-1, [-5 10 -1], [0 1 2]), ...
           @() ricemath.finitemath.xnpv_with(0.1, [-5 10], [0 365], 0), ...
           @() ricemath.finitemath.xirr([5 10], [0 365], 0.1), ...
           @() ricemath.finitemath.xirr_all([5 10], [0 365], -0.5, 5), ...
           @() ricemath.finitemath.npv_dated(0.1, [-5 10], [0 NaN]), ...
           @() ricemath.finitemath.irr_dated([5 10], [0 1]), ...
           @() ricemath.finitemath.xnpv_u(0.1, -1, [-5 10], [0 0], [0 365]), ...
           @() ricemath.finitemath.xirr_u([5 10], [0 0], [0 365], 0.1)};
    for index = 1:numel(bad)
        [result, err] = bad{index}();
        assert(isempty(result) && strcmp(err.kind_name, 'invalid_input'), ...
               sprintf('case %d', index));
        try
            bad{index}();
            error('test:missing_error', 'Expected a C error');
        catch thrown
            assert(strcmp(thrown.identifier, 'ricemath:finitemath:invalid_input'), thrown.message);
        end
    end
    try
        ricemath.finitemath.xnpv(0.1, [-5 10], [0 1.5]);
        error('test:missing_error', 'Expected an error for a day number with a fraction');
    catch thrown
        assert(strcmp(thrown.identifier, 'ricemath:finitemath:invalid_input'));
    end
    try
        ricemath.finitemath.xnpv(0.1, [-5 10], [0 365 730]);
        error('test:missing_error', 'Expected a length error');
    catch thrown
        assert(strncmp(thrown.identifier, 'ricemath:finitemath:', 20));
    end
end

function lp_checks()
    % LP_CHECKS Solve the textbook program with lp_solve and lp_solve_exact; check invalid inputs.
    a = [1 0 0 2 3 2];
    got = ricemath.finitemath.lp_solve(0, 2, 3, [3 5], a, [-1 -1 -1], [4 12 18]);
    assert(numel(got) == 2 + 2 * 2 + 2 * 3);
    assert(got(1) == 0 && abs(got(2) - 36) <= 1e-12 && all(abs(got(3:4) - [2; 6]) <= 1e-12));
    one = ones(1, 2);
    exact = ricemath.finitemath.lp_solve_exact(0, 2, 3, [3 5], one, a, ones(1, 6), [-1 -1 -1], ...
                                               [4 12 18], ones(1, 3));
    cells = 1 + 2 * 2 + 2 * 3;
    assert(numel(exact) == 1 + 2 * cells && exact(1) == 0);
    assert(exact(2) == 36 && exact(2 + cells) == 1 && all(exact(3:4) == [2; 6]));
    infeasible = ricemath.finitemath.lp_solve(0, 1, 2, 1, [1 1], [-1 1], [1 2]);
    assert(isequal(infeasible, 1));
    bad = {@() ricemath.finitemath.lp_solve(0, 0, 3, [3 5], a, [-1 -1 -1], [4 12 18]), ...
           @() ricemath.finitemath.lp_solve(0, 2, 3, [3 5], a, [-1 -1 7], [4 12 18]), ...
           @() ricemath.finitemath.lp_solve_exact(0, 2, 3, [3 5], [1 0], a, ones(1, 6), ...
                                                  [-1 -1 -1], [4 12 18], ones(1, 3))};
    for index = 1:numel(bad)
        [result, err] = bad{index}();
        assert(isempty(result) && ~isempty(err.kind_name), sprintf('lp case %d', index));
    end
    try
        ricemath.finitemath.lp_solve(0, 2, 3, [3 5], a, [-1 -1 -1], [4 12]);
        error('test:missing_error', 'Expected a length error');
    catch thrown
        assert(strncmp(thrown.identifier, 'ricemath:finitemath:', 20));
    end
end

%!test
%! test_dated();
