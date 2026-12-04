/* Scalar MATLAB/Octave gateway. No numerical formula is implemented here. */
#include "mex.h"
#include "ricemath_finite_math.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

struct binding { const char *name; int count; const char *kinds; };
#include "ricemath_finitemath_mex_table.h"

static double element(const mxArray *array, size_t index)
{
    return mxIsSingle(array) ? (double)((const float *)mxGetData(array))[index]
                             : ((const double *)mxGetData(array))[index];
}

static double argument(const mxArray *array, size_t index, char kind)
{
    const double value = element(array, index);
    if (kind != 'f' && (!isfinite(value) || value != floor(value) || value < 0 ||
        value > (kind == 'w' ? 1.0 : (double)UINT32_MAX))) {
        mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "Invalid integer argument");
        return 0;
    }
    return value;
}

static mxArray *compute(size_t function, int nrhs, const mxArray *prhs[])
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
            char id[96];
            (void)snprintf(id, sizeof(id), "ricemath:finitemath:%s", rm_finite_error_kind_name(code));
            mxDestroyArray(result);
            mexErrMsgIdAndTxt(id, "%s: %s", detail.field, detail.reason);
            return NULL;
        }
        if (single) { ((float *)mxGetData(result))[i] = (float)value; }
        else { ((double *)mxGetData(result))[i] = value; }
    }
    return result;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[128];
    if (nrhs < 1 || nlhs > 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "Expected a function name");
        return;
    }
    const size_t count = sizeof(bindings) / sizeof(bindings[0]);
    mxArray *result = NULL;
    if (strcmp(name, "version") == 0 && nrhs == 1) {
        result = mxCreateString(rm_finite_version());
    } else if (strcmp(name, "functions") == 0 && nrhs == 1) {
        result = mxCreateCellMatrix((mwSize)(count + 1), 1);
        for (size_t i = 0; i < count; ++i) {
            mxSetCell(result, (mwIndex)i, mxCreateString(bindings[i].name));
        }
        mxSetCell(result, (mwIndex)count, mxCreateString("version"));
    } else {
        size_t function = 0;
        while (function < count && strcmp(name, bindings[function].name) != 0) { ++function; }
        if (function == count || nrhs - 1 != bindings[function].count) {
            mexErrMsgIdAndTxt("ricemath:finitemath:invalid_input", "Unknown function or argument count");
            return;
        }
        result = compute(function, nrhs, prhs);
    }
    if (nlhs > 0) { plhs[0] = result; }
    else { mxDestroyArray(result); }
}
