/* Included by harness.c; the gate compiles that translation unit. */
static int example_line(HMODULE dll, size_t index, char *out, size_t capacity) {
    static const struct {
        const char *function;
        const char *formula;
        double args[3];
        double when;
    } examples[] = {
        {"simple_interest", "FINITEMATH.SIMPLE_INTEREST(1000,0.05,2)", {1000, 0.05, 2}, 0},
        {"annuity_pv", "FINITEMATH.ANNUITY_PV(0.01,12,100,0)", {0.01, 12, 100}, 0},
        {"straight_line", "FINITEMATH.STRAIGHT_LINE(1200,200,5)", {1200, 200, 5}, 0},
        {"annuity_pv", "FINITEMATH.ANNUITY_PV(-1,12,100,0)", {-1, 12, 100}, 0}
    };
    const XLOPER12 *value = invoke(dll, examples[index].function, examples[index].args, 3, examples[index].when);
    if (value == NULL) { return 0; }
    int length = -1;
    if (index < 3 && value->xltype == xltypeNum) {
        length = snprintf(out, capacity, "%s = %.12g", examples[index].formula, value->val.num);
    } else if (index == 3 && value->xltype == xltypeErr && value->val.err == xlerrNum) {
        length = snprintf(out, capacity, "%s = #NUM!", examples[index].formula);
    }
    return length >= 0 && (size_t)length < capacity;
}

static int doc_line(FILE *file, char *line, size_t capacity) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    size_t length = strlen(line);
    while (length > 0 && (line[length - 1] == '\n' || line[length - 1] == '\r')) {
        line[--length] = '\0';
    }
    return 1;
}

static unsigned check_example(FILE *file, HMODULE dll, size_t *line_number) {
    char documented[512] = {0};
    if (!doc_line(file, documented, sizeof documented) || strcmp(documented, "```text") != 0) {
        (void)fprintf(stderr, "XLL docs: expected text fence at line %llu: %s\n", (unsigned long long)(*line_number + 1), documented);
        return 1;
    }
    ++*line_number;
    for (size_t i = 0; i < 4; ++i) {
        char actual[256] = {0};
        if (!example_line(dll, i, actual, sizeof actual)) {
            (void)fprintf(stderr, "XLL docs: example UDF %llu failed\n", (unsigned long long)(i + 1));
            return 1;
        }
        (void)puts(actual);
        ++*line_number;
        if (!doc_line(file, documented, sizeof documented) || strcmp(documented, actual) != 0) {
            (void)fprintf(stderr, "XLL docs: first differing line %llu\n  document: %s\n  harness:  %s\n", (unsigned long long)*line_number, documented, actual);
            return 1;
        }
    }
    ++*line_number;
    if (!doc_line(file, documented, sizeof documented) || strcmp(documented, "```") != 0) {
        (void)fprintf(stderr, "XLL docs: expected closing fence at line %llu: %s\n", (unsigned long long)*line_number, documented);
        return 1;
    }
    return 0;
}

static unsigned check_doc_ids(const unsigned *documented) {
    unsigned missing = 0;
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        if (documented[i] == 1) { continue; }
        (void)fprintf(stderr, "XLL docs: FINITEMATH.%s needs exactly one function table row (found %u)\n", names[i], documented[i]);
        ++missing;
    }
    return missing;
}

static unsigned check_docs(HMODULE dll) {
    static const char *const required[] = {
        "64-bit Excel for Windows only", "not signed", "Build the XLL from a checkout",
        "never code-signed", "Properties", "Unblock", "SmartScreen",
        "Do these steps by hand", "No Microsoft SDK file", "size checks", "MIT OR Apache-2.0"
    };
    unsigned present[sizeof required / sizeof required[0]] = {0};
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) {
        (void)fprintf(stderr, "XLL docs: cannot read docs/excel-xll.md\n");
        return 1;
    }
    unsigned documented[42] = {0};
    unsigned errors = 0;
    unsigned markers = 0;
    size_t line_number = 0;
    char line[512];
    while (doc_line(file, line, sizeof line)) {
        ++line_number;
        for (size_t i = 0; i < sizeof required / sizeof required[0]; ++i) {
            present[i] |= (unsigned)(strstr(line, required[i]) != NULL);
        }
        if (strstr(line, "TODO") != NULL) {
            (void)fprintf(stderr, "XLL docs: unfinished text at line %llu: %s\n", (unsigned long long)line_number, line);
            ++errors;
        }
        for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
            char row[96];
            (void)snprintf(row, sizeof row, "| `FINITEMATH.%s` |", names[i]);
            if (strncmp(line, row, strlen(row)) == 0) { ++documented[i]; }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++markers;
            errors += check_example(file, dll, &line_number);
        }
    }
    if (ferror(file) != 0) { ++errors; }
    (void)fclose(file);
    for (size_t i = 0; i < sizeof required / sizeof required[0]; ++i) {
        if (present[i] != 0) { continue; }
        (void)fprintf(stderr, "XLL docs: missing required guidance: %s\n", required[i]);
        ++errors;
    }
    if (markers != 1) {
        (void)fprintf(stderr, "XLL docs: expected one example marker, found %u\n", markers);
        ++errors;
    }
    return errors + check_doc_ids(documented);
}
