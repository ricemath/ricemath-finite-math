/* Header-style file included by harness.c before main; the gate compiles that translation unit.
 * u_names and seen_u are declared there.
 * Checks the _U worksheet functions against tests/data/uncertain_reference.tsv. */
typedef XLOPER12 *(WINAPI *D2)(double, double);
typedef XLOPER12 *(WINAPI *D3)(double, double, double);
typedef XLOPER12 *(WINAPI *D4)(double, double, double, double);
typedef XLOPER12 *(WINAPI *D5)(double, double, double, double, double);
typedef XLOPER12 *(WINAPI *D6)(double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *D7)(double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *D8)(double, double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *D9)(double, double, double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *D10)(double, double, double, double, double, double, double, double, double, double);
static XLOPER12 *call_doubles(FARPROC raw, const double *a, size_t n) {
    union { FARPROC raw; D2 f2; D3 f3; D4 f4; D5 f5; D6 f6; D7 f7; D8 f8; D9 f9; D10 f10; } f = {.raw = raw};
    switch (n) {
    case 2: return f.f2(a[0], a[1]);
    case 3: return f.f3(a[0], a[1], a[2]);
    case 4: return f.f4(a[0], a[1], a[2], a[3]);
    case 5: return f.f5(a[0], a[1], a[2], a[3], a[4]);
    case 6: return f.f6(a[0], a[1], a[2], a[3], a[4], a[5]);
    case 7: return f.f7(a[0], a[1], a[2], a[3], a[4], a[5], a[6]);
    case 8: return f.f8(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
    case 9: return f.f9(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8]);
    case 10: return f.f10(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9]);
    default: return NULL;
    }
}
static double extra_value(const char *extra, const char *key) {
    const char *at = strstr(extra, key);
    return at == NULL ? 0 : strtod(at + strlen(key), NULL);
}
/* Plain arguments in worksheet order from the reference row; returns their count. */
static size_t plain_args(const char *fn, const char *extra, const double *r, double *out) {
    const double when = extra_value(extra, "when=");
    size_t n = 0;
    if (strcmp(fn, "ipmt") == 0 || strcmp(fn, "ppmt") == 0) {
        const double v[] = {r[0], extra_value(extra, "per="), r[1], r[2], r[3], when};
        n = 6; (void)memcpy(out, v, sizeof v);
    } else if (strcmp(fn, "compound_amount") == 0) {
        const double v[] = {r[0], r[1], extra_value(extra, "m="), r[2]};
        n = 4; (void)memcpy(out, v, sizeof v);
    } else if (strcmp(fn, "effective_rate") == 0 || strcmp(fn, "nominal_rate") == 0) {
        const double v[] = {r[0], extra_value(extra, "m=")};
        n = 2; (void)memcpy(out, v, sizeof v);
    } else if (strcmp(fn, "sum_of_years_digits") == 0) {
        const double v[] = {r[0], r[1], extra_value(extra, "life="), extra_value(extra, "period=")};
        n = 4; (void)memcpy(out, v, sizeof v);
    } else if (strcmp(fn, "fv") == 0 || strcmp(fn, "pv") == 0 || strcmp(fn, "pmt") == 0 || strcmp(fn, "nper") == 0 || strcmp(fn, "rate") == 0) {
        const double v[] = {r[0], r[1], r[2], r[3], when};
        n = 5; (void)memcpy(out, v, sizeof v);
    } else if (strcmp(fn, "simple_interest") == 0 || strcmp(fn, "continuous_amount") == 0 || strcmp(fn, "time_to_multiple") == 0) {
        n = strcmp(fn, "time_to_multiple") == 0 ? 2 : 3;
        for (size_t i = 0; i < n; ++i) { out[i] = r[i]; }
    }
    return n;
}
static size_t read_list(const char *text, double *out, size_t capacity) {
    size_t n = 0; char *tail = NULL; const char *at = text;
    while (n < capacity && *at != '\0') {
        out[n++] = strtod(at, &tail);
        at = *tail == ',' ? tail + 1 : tail;
        if (tail == at && *tail != '\0') { break; }
    }
    return n;
}
static int note_is(const XLOPER12 *cell, const char *text) {
    return cell->xltype == xltypeStr && equals(cell, text);
}
static int split_row(char *line, char **fields) {
    size_t count = 0; char *cursor = line;
    while (count < 6) {
        fields[count++] = cursor;
        char *tab = strchr(cursor, '\t');
        if (tab == NULL) { break; }
        *tab = '\0'; cursor = tab + 1;
    }
    return count == 6;
}
static int check_row(HMODULE dll, char **fields) {
    double reals[8] = {0}; double devs[8] = {0}; double all[16] = {0};
    const size_t nr = read_list(fields[2], reals, 8); const size_t nd = read_list(fields[3], devs, 8);
    const double want_sd = strtod(fields[5], NULL);
    const size_t n = plain_args(fields[0], fields[1], reals, all);
    char name[96];
    (void)snprintf(name, sizeof name, "xll_%s", fields[0]); FARPROC plain = GetProcAddress(dll, name);
    (void)snprintf(name, sizeof name, "xll_%s_u", fields[0]); FARPROC uncertain = GetProcAddress(dll, name);
    if (nr != nd || n < 2 || plain == NULL || uncertain == NULL || n + nd > 10) { return 0; }
    const XLOPER12 *expected = call_doubles(plain, all, n);
    const double expected_value = expected != NULL && expected->xltype == xltypeNum ? expected->val.num : (double)NAN;
    for (size_t i = 0; i < nd; ++i) { all[n + i] = devs[i]; }
    const XLOPER12 *row = call_doubles(uncertain, all, n + nd);
    if (row == NULL || row->xltype != xltypeMulti || row->val.array.rows != 1 || row->val.array.columns != 3) { return 0; }
    const XLOPER12 *cells_u = row->val.array.lparray;
    scalar(&cells_u[0], expected_value);
    check(cells_u[1].xltype == xltypeNum && fabs(cells_u[1].val.num - want_sd) <= fmax(1e-9 * fabs(want_sd), 1e-12));
    check(cells_u[2].xltype == xltypeStr);
    return 1;
}
static void check_reference(HMODULE dll, const char *path) {
    FILE *file = path == NULL ? NULL : fopen(path, "r");
    if (file == NULL) { check(0); return; }
    char line[1024]; unsigned rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        char *fields[6] = {0};
        if (line[0] == '#' || line[0] == '\n') { continue; }
        if (split_row(line, fields) && check_row(dll, fields)) { ++rows; } else { (void)fprintf(stderr, "reference row failed: %s\n", fields[0]); check(0); }
    }
    (void)fclose(file);
    check(rows >= 40);
}
static void check_u_edges(HMODULE dll) {
    union { FARPROC raw; XLOPER12 *(WINAPI *f)(double, double, double, double, double, double, double, double, double); } fv = {.raw = GetProcAddress(dll, "xll_fv_u")};
    if (fv.raw == NULL) { check(0); return; }
    /* Empty cells reach the UDF as 0: an exact call has std_dev 0 and an empty note. */
    const XLOPER12 *exact = fv.f(0.01, 12, -100, 0, 0, 0, 0, 0, 0);
    check(exact != NULL && exact->xltype == xltypeMulti && exact->val.array.lparray[1].val.num == 0 && note_is(&exact->val.array.lparray[2], ""));
    /* Negative, infinite or NaN std_dev is a refused call. */
    numeric_error(fv.f(0.01, 12, -100, 0, 0, -1, 0, 0, 0)); numeric_error(fv.f(0.01, 12, -100, 0, 0, INFINITY, 0, 0, 0));
    numeric_error(fv.f(0.01, 12, -100, 0, 0, NAN, 0, 0, 0));
    /* A nominal value outside the range is an error, as in the plain call. */
    numeric_error(fv.f(-2, 12, -100, 0, 0, 0.01, 0, 0, 0));
    /* Two standard deviations leave the range of rate: complete result with the near_limit note. */
    const XLOPER12 *edge = fv.f(-0.99, 12, -100, 0, 0, 0.01, 0, 0, 0);
    check(edge != NULL && edge->xltype == xltypeMulti && note_is(&edge->val.array.lparray[2], "near_limit: rate"));
}
static void check_uncertain(HMODULE dll, int argc, char **argv) {
    check_reference(dll, argc > 4 ? argv[4] : NULL);
    check_u_edges(dll);
}
static int u_registered(unsigned released_count) {
    int all = released_count == 44 + U_COUNT;
    for (size_t i = 0; i < U_COUNT; ++i) { all &= seen_u[i] == 1; }
    return all;
}
