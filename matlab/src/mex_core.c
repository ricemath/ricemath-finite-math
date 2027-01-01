/* MATLAB/Octave gateway. No numerical formula is implemented here. */
#include "mex.h"
#include "ricemath_finite_math_uncertain.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
struct binding { const char *name; int count; const char *kinds; };
static double element(const mxArray *array, size_t index)
{
    return mxIsSingle(array) ? (double)((const float *)mxGetData(array))[index]
                             : ((const double *)mxGetData(array))[index];
}

static double argument(const mxArray *array, size_t index, char kind)
{
    const double value = element(array, index);
    if (kind != 'f' && (!isfinite(value) || value != floor(value) ||
        value < (kind == 'w' ? (double)INT32_MIN : 0.0) ||
        value > (kind == 'w' ? (double)INT32_MAX : (double)UINT32_MAX))) {
        mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "Invalid integer argument");
        return 0;
    }
    return value;
}
/* Limit every element count before allocation or dimension arithmetic. */
static size_t product(size_t a, size_t b)
{
    if (b != 0 && a > SIZE_MAX / sizeof(double) / b) {
        mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "Array size overflow");
        return 0;
    }
    return a * b;
}
static size_t sum(size_t a, size_t b)
{
    if (a > SIZE_MAX / sizeof(double) - b) {
        mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "Workspace size overflow");
        return 0;
    }
    return a + b;
}
static double scalar(const mxArray *array, char kind)
{
    if (mxGetNumberOfElements(array) != 1) {
        mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "Expected a scalar");
        return 0;
    }
    if (kind == 'z') {
        const double value = element(array, 0);
        if (!isfinite(value) || value < 0 || value != floor(value) ||
            value > 9007199254740991.0 || value >= (double)(SIZE_MAX / sizeof(double))) {
            mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "Invalid dimension");
            return 0;
        }
        return value;
    }
    return argument(array, 0, kind);
}
static mxArray *error_detail(int32_t code, const rm_finite_error_detail *detail);
static int32_t *int32_data(const mxArray *array, size_t count)
{
    int32_t *data = mxCalloc(count ? count : 1, sizeof(int32_t));
    for (size_t i = 0; i < count; ++i) {
        const double value = element(array, i);
        if (!isfinite(value) || value != floor(value) || fabs(value) > 2147483647.0) {
            mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "Relations must be integers");
            return data;
        }
        data[i] = (int32_t)value;
    }
    return data;
}
/* Day numbers must be whole numbers that a double holds exactly. */
static int64_t *day_data(const mxArray *array, size_t count)
{
    int64_t *data = mxCalloc(count ? count : 1, sizeof(int64_t));
    for (size_t i = 0; i < count; ++i) {
        const double value = element(array, i);
        if (!isfinite(value) || value != floor(value) || fabs(value) > 9007199254740991.0) {
            mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "Day numbers must be integers");
            return data;
        }
        data[i] = (int64_t)value;
    }
    return data;
}
static int vector_length(const mxArray *array, size_t expected, const char *name,
                         unsigned position, mxArray **error)
{
    if (mxGetNumberOfDimensions(array) > 2 ||
        (mxGetNumberOfElements(array) != 0 && mxGetM(array) != 1 && mxGetN(array) != 1)) {
        mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "%s must be a vector", name);
        return 0;
    }
    if (mxGetNumberOfElements(array) != expected) {
        rm_finite_error_detail detail = {0};
        detail.code = (int32_t)(2U + 256U * (position + 1U));
        detail.set = RM_FINITE_DETAIL_EXPECTED | RM_FINITE_DETAIL_FOUND;
        detail.expected = expected;
        detail.found = mxGetNumberOfElements(array);
        (void)snprintf(detail.field, sizeof(detail.field), "%s", name);
        *error = error_detail(detail.code, &detail);
        return 0;
    }
    return 1;
}
static mxArray *numeric(size_t count, int single)
{
    (void)product(count, 1);
    return mxCreateNumericMatrix((mwSize)count, 1, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
}
static void *vector_data(const mxArray *array, int single)
{
    const size_t count = mxGetNumberOfElements(array);
    (void)product(count, 1);
    void *data = mxCalloc(count ? count : 1, sizeof(double));
    for (size_t i = 0; i < count; ++i) {
        if (single) { ((float *)data)[i] = (float)element(array, i); }
        else { ((double *)data)[i] = element(array, i); }
    }
    return data;
}
static mxArray *error_detail(int32_t code, const rm_finite_error_detail *detail)
{
    if (code == 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
    const char *names[] = {"status", "kind_name", "field", "reason"};
    mxArray *error = mxCreateStructMatrix(1, 1, 4, names);
    mxSetField(error, 0, "status", mxCreateDoubleScalar(code));
    mxSetField(error, 0, "kind_name", mxCreateString(rm_finite_error_kind_name(code)));
    mxSetField(error, 0, "field", mxCreateString(detail->field));
    mxSetField(error, 0, "reason", mxCreateString(detail->reason));
    const char *numbers[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t integers[] = {detail->expected, detail->found, detail->index};
    const double values[] = {detail->expected_value, detail->found_value};
    for (unsigned i = 0; i < 5; ++i) {
        if ((detail->set & (1U << i)) == 0) { continue; }
        mxArray *value;
        if (i < 3) {
            value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
            *(uint64_t *)mxGetData(value) = integers[i];
        } else { value = mxCreateDoubleScalar(values[i - 3]); }
        (void)mxAddField(error, numbers[i]);
        mxSetField(error, 0, numbers[i], value);
    }
    return error;
}
static mxArray *dimension_error(const char *name, unsigned position, mxArray **error)
{
    rm_finite_error_detail detail = {0};
    detail.code = (int32_t)(1U + 256U * (position + 1U));
    (void)snprintf(detail.field, sizeof(detail.field), "%s", name);
    (void)snprintf(detail.reason, sizeof(detail.reason), "must be at least 1");
    *error = error_detail(detail.code, &detail);
    return mxCreateDoubleMatrix(0, 0, mxREAL);
}
#include "ricemath_finitemath_mex_table.h"
static mxArray *compute_vector(size_t function, int nrhs, const mxArray *prhs[], mxArray **error)
{
    int single = 0;
    for (int j = 1; j < nrhs; ++j) {
        if ((!mxIsDouble(prhs[j]) && !mxIsSingle(prhs[j])) || mxIsComplex(prhs[j]) ||
            mxIsSparse(prhs[j])) {
            mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "Expected full real inputs");
            return NULL;
        }
        single = single || mxIsSingle(prhs[j]);
    }
    return evaluate_vector(function, single, prhs + 1, error);
}
static mxArray *compute(size_t function, int nrhs, const mxArray *prhs[], mxArray **error)
{
    int single = 0;
    const size_t length = mxGetNumberOfElements(prhs[1]);
    for (int j = 1; j < nrhs; ++j) {
        if ((!mxIsDouble(prhs[j]) && !mxIsSingle(prhs[j])) || mxIsComplex(prhs[j]) ||
            mxIsSparse(prhs[j]) || mxGetNumberOfElements(prhs[j]) != length) {
            mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "Expected expanded real arrays");
            return NULL;
        }
        single = single || mxIsSingle(prhs[j]);
    }
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(prhs[1]),
        mxGetDimensions(prhs[1]), single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    for (size_t i = 0; i < length; ++i) {
        double args[6] = {0};
        for (int j = 1; j < nrhs; ++j) {
            args[j - 1] = argument(prhs[j], i, bindings[function].kinds[j - 1]);
        }
        double value = 0;
        rm_finite_error_detail detail = {0};
        const int32_t code = evaluate(function, single, args, &value, &detail);
        if (code != 0) {
            *error = error_detail(code, &detail);
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        if (single) { ((float *)mxGetData(result))[i] = (float)value; }
        else { ((double *)mxGetData(result))[i] = value; }
    }
    return result;
}
/* Measured inputs: values, deviations and record flags arrive as row vectors of every argument. */
static void integer_argument(double value, char kind)
{
    if (!isfinite(value) || value != floor(value) ||
        value < (kind == 'w' ? (double)INT32_MIN : 0.0) ||
        value > (kind == 'w' ? (double)INT32_MAX : (double)UINT32_MAX)) {
        mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "Invalid integer argument");
    }
}
static mxArray *measured_result(double value, double deviation, const double *grad, size_t count,
                                const char *unavailable)
{
    const char *fields[] = {"value", "std_dev", "gradient", "unavailable"};
    mxArray *result = mxCreateStructMatrix(1, 1, 4, fields);
    mxArray *gradient = mxCreateDoubleMatrix(1, (mwSize)count, mxREAL);
    for (size_t i = 0; i < count; ++i) { mxGetPr(gradient)[i] = grad[i]; }
    mxSetField(result, 0, "value", mxCreateDoubleScalar(value));
    mxSetField(result, 0, "std_dev", mxCreateDoubleScalar(deviation));
    mxSetField(result, 0, "gradient", gradient);
    mxSetField(result, 0, "unavailable", mxCreateString(unavailable));
    return result;
}
struct measured_input { double v[8]; double s[8]; double ints[4]; size_t reals; };
static int measured_arguments(size_t function, const mxArray *prhs[], struct measured_input *in)
{
    const size_t count = (size_t)bindings[function].count;
    size_t whole = 0;
    for (size_t i = 0; i < count && i < 8; ++i) {
        const double value = element(prhs[1], i);
        const char kind = bindings[function].kinds[i];
        if (kind == 'f') {
            in->v[in->reals] = value;
            in->s[in->reals] = element(prhs[2], i);
            ++in->reals;
            continue;
        }
        integer_argument(value, kind);
        if (element(prhs[3], i) != 0.0) {
            mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input",
                              "A measured input is allowed only for a real input");
            return 0;
        }
        in->ints[whole % 4] = value;
        ++whole;
    }
    return 1;
}
static mxArray *compute_measured(size_t function, int nrhs, const mxArray *prhs[], mxArray **error)
{
    const size_t count = (size_t)bindings[function].count;
    if (nrhs != 5 || uncertain_names[function][0] == NULL) {
        mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "No measured inputs for this function");
        return NULL;
    }
    for (int j = 1; j < 5; ++j) {
        if (!mxIsDouble(prhs[j]) || mxIsComplex(prhs[j]) || mxGetNumberOfElements(prhs[j]) !=
            (j == 4 ? 1U : count)) {
            mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "Expected full real arguments");
            return NULL;
        }
    }
    struct measured_input in = {{0}, {0}, {0}, 0};
    double grad[8] = {0};
    if (!measured_arguments(function, prhs, &in)) { return NULL; }
    double result_value = 0;
    double result_dev = 0;
    int32_t note = 0;
    rm_finite_error_detail detail = {0};
    const int32_t code = evaluate_uncertain(function, element(prhs[4], 0) != 0.0, in.v, in.s,
                                            in.ints, &result_value, &result_dev, &note, grad,
                                            &detail);
    if (code != 0) {
        *error = error_detail(code, &detail);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    if ((note & 255) == RM_FINITE_NOTE_NEAR_LIMIT) {
        const int position = (note >> 8) - 1;
        mexWarnMsgIdAndTxt("ricemath:finitemath:near_limit", "near_limit: %s",
                           position >= 0 && (size_t)position < in.reals ?
                           uncertain_names[function][position] : "the result");
    }
    return measured_result(result_value, result_dev, grad, in.reals,
                           (note & 255) == RM_FINITE_NOTE_UNAVAILABLE ?
                           rm_finite_math_note_text(note) : "");
}

static mxArray *dispatch(const char *name, int nrhs, const mxArray *prhs[], mxArray **error)
{
    const size_t count = sizeof(bindings) / sizeof(bindings[0]);
    const int measured = strncmp(name, "measured:", 9) == 0;
    size_t function = 0;
    while (function < count && strcmp(name + (measured ? 9 : 0), bindings[function].name) != 0) {
        ++function;
    }
    if (measured && function < count) { return compute_measured(function, nrhs, prhs, error); }
    if (function == count || nrhs - 1 != bindings[function].count) {
        mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "Unknown function or argument count");
        return NULL;
    }
    return bindings[function].kinds[0] == 'v' ? compute_vector(function, nrhs, prhs, error)
                                             : compute(function, nrhs, prhs, error);
}


static mxArray *function_names(void)
{
    const size_t count = sizeof(bindings) / sizeof(bindings[0]);
    mxArray *names = mxCreateCellMatrix((mwSize)(count + 3), 1);
    for (size_t i = 0; i < count; ++i) {
        mxSetCell(names, (mwIndex)i, mxCreateString(bindings[i].name));
    }
    mxSetCell(names, (mwIndex)count, mxCreateString("version"));
    mxSetCell(names, (mwIndex)(count + 1), mxCreateString("error_kind"));
    mxSetCell(names, (mwIndex)(count + 2), mxCreateString("status_name"));
    return names;
}

/* Error helpers accept the complete signed C status without array expansion. */
static mxArray *status_helper(const char *name, int nrhs, const mxArray *prhs[])
{
    if (nrhs != 2 || (!mxIsDouble(prhs[1]) && !mxIsSingle(prhs[1])) ||
        mxIsComplex(prhs[1]) || mxIsSparse(prhs[1])) {
        mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "Expected a real status scalar");
        return NULL;
    }
    const int32_t code = (int32_t)scalar(prhs[1], 'w');
    return strcmp(name, "error_kind") == 0 ? mxCreateDoubleScalar(rm_finite_error_kind(code))
                                          : mxCreateString(rm_finite_status_name(code));
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[128];
    if (nrhs < 1 || nlhs > 2 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "Expected a function name");
        return;
    }
    mxArray *result = NULL;
    mxArray *error = NULL;
    if (strcmp(name, "version") == 0 && nrhs == 1) {
        result = mxCreateString(rm_finite_version());
    } else if (strcmp(name, "error_kind") == 0 || strcmp(name, "status_name") == 0) {
        result = status_helper(name, nrhs, prhs);
    } else if (strcmp(name, "functions") == 0 && nrhs == 1) {
        result = function_names();
    } else {
        result = dispatch(name, nrhs, prhs, &error);
    }
    if (error == NULL) { error = mxCreateDoubleMatrix(0, 0, mxREAL); }
    if (nlhs > 1) { plhs[1] = error; }
    else { mxDestroyArray(error); }
    if (nlhs > 0) { plhs[0] = result; }
    else { mxDestroyArray(result); }
}
