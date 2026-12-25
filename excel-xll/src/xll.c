#include <stddef.h>
/* MinGW declares size_t here; retain it across include-cleaner versions. */
#include <corecrt.h> // IWYU pragma: keep
#include "xll_abi.h"
#include "ricemath_finite_math.h"
#include "ricemath_finite_math_uncertain.h"
#include <math.h>
#include <float.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <winnt.h>
#include <heapapi.h>
#include <libloaderapi.h>
#include <stdint.h>

typedef int (WINAPI *Callback)(int, int, XLOPER12 **, XLOPER12 *);
static Callback excel;
/* Excel12v uses result before count; the host callback uses result last. */
static int Excel12v(int fn, XLOPER12 *value, int count, XLOPER12 **args) {
    return excel(fn, count, args, value);
}
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 *cells;
static XLOPER12 *error(int32_t code) {
    int32_t kind = rm_finite_error_kind(code);
    result.xltype = xltypeErr;
    result.val.err = kind == RM_FINITE_INVALID_INPUT || kind == RM_FINITE_NO_VALUE || kind == RM_FINITE_INVALID_STD_DEV ? xlerrNum : xlerrValue;
    return &result;
}
static int integer(double number, double minimum, double maximum) {
    return (number >= -DBL_MAX && number <= DBL_MAX) && number >= minimum && number <= maximum && floor(number) == number;
}
static XLOPER12 *number(int32_t code, double value) {
    if (code != RM_FINITE_OK) { return error(code); }
    result.xltype = xltypeNum; result.val.num = value; return &result;
}
typedef int32_t (*Scalar3)(double, uint32_t, double, double *, rm_finite_error_detail *);
typedef int32_t (*Scalar4)(double, uint32_t, double, uint32_t, double *, rm_finite_error_detail *);
typedef int32_t (*Schedule)(double, uint32_t, double, rm_finite_period *, rm_finite_error_detail *);
static XLOPER12 *three(Scalar3 fn, double rate, double nper, double principal) {
    if (!integer(nper, 1, UINT32_MAX)) { return error(RM_FINITE_INVALID_INPUT); }
    double value = 0;
    int32_t code = fn(rate, (uint32_t)nper, principal, &value, NULL);
    return number(code, value);
}
static XLOPER12 *four(Scalar4 fn, double rate, double nper, double principal, double k) {
    if (!integer(nper, 1, UINT32_MAX) || !integer(k, 0, nper)) { return error(RM_FINITE_INVALID_INPUT); }
    double value = 0;
    int32_t code = fn(rate, (uint32_t)nper, principal, (uint32_t)k, &value, NULL);
    return number(code, value);
}
static XLOPER12 *schedule_rows(Schedule fn, double rate, uint32_t count, double principal) {
    rm_finite_period *periods = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, (size_t)count * sizeof(*periods));
    if (periods == NULL) { return error(RM_FINITE_UNKNOWN_ERROR); }
    int32_t code = fn(rate, count, principal, periods, NULL);
    if (code != RM_FINITE_OK) { (void)HeapFree(GetProcessHeap(), 0, periods); return error(code); }
    XLOPER12 *next = cells == NULL ? HeapAlloc(GetProcessHeap(), 0, (size_t)count * 5 * sizeof(*cells)) : HeapReAlloc(GetProcessHeap(), 0, cells, (size_t)count * 5 * sizeof(*cells));
    if (next == NULL) { (void)HeapFree(GetProcessHeap(), 0, periods); return error(RM_FINITE_UNKNOWN_ERROR); }
    cells = next;
    for (size_t i = 0; i < count; ++i) {
        const double row[] = {(double)periods[i].number, periods[i].payment, periods[i].interest, periods[i].principal, periods[i].balance};
        for (size_t j = 0; j < 5; ++j) { cells[i * 5 + j].xltype = xltypeNum; cells[i * 5 + j].val.num = row[j]; }
    }
    (void)HeapFree(GetProcessHeap(), 0, periods);
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = (int32_t)count; result.val.array.columns = 5; return &result;
}
static XLOPER12 *schedule(Schedule fn, double rate, double nper, double principal) {
    /* Excel's worksheet row limit also bounds allocation and index arithmetic. */
    if (!integer(nper, 1, 1048576) || !(rate >= -DBL_MAX && rate <= DBL_MAX) || rate <= -1 || !(principal >= -DBL_MAX && principal <= DBL_MAX)) { return error(RM_FINITE_INVALID_INPUT); }
    return schedule_rows(fn, rate, (uint32_t)nper, principal);
}
typedef int32_t (*Fn_ddd)(double, double, double, double *, rm_finite_error_detail *); static XLOPER12 *ddd(Fn_ddd fn, double a, double b, double c) { if (!(1)) { return error(RM_FINITE_INVALID_INPUT); } double value = 0; int32_t code = fn(a,b,c, &value, NULL); return number(code, value); }
#define PARAM_ddd double a, double b, double c
#define ARGS_ddd a, b, c
#define TYPE_ddd "QBBB$"
#define NAMES_ddd "a,b,c"
typedef int32_t (*Fn_dddd)(double, double, double, double, double *, rm_finite_error_detail *); static XLOPER12 *dddd(Fn_dddd fn, double a, double b, double c, double d) { if (!(1)) { return error(RM_FINITE_INVALID_INPUT); } double value = 0; int32_t code = fn(a,b,c,d, &value, NULL); return number(code, value); }
#define PARAM_dddd double a, double b, double c, double d
#define ARGS_dddd a, b, c, d
#define TYPE_dddd "QBBBB$"
#define NAMES_dddd "a,b,c,d"
typedef int32_t (*Fn_dd)(double, double, double *, rm_finite_error_detail *); static XLOPER12 *dd(Fn_dd fn, double a, double b) { if (!(1)) { return error(RM_FINITE_INVALID_INPUT); } double value = 0; int32_t code = fn(a,b, &value, NULL); return number(code, value); }
#define PARAM_dd double a, double b
#define ARGS_dd a, b
#define TYPE_dd "QBB$"
#define NAMES_dd "a,b"
typedef int32_t (*Fn_du)(double, uint32_t, double *, rm_finite_error_detail *); static XLOPER12 *du(Fn_du fn, double a, double b) { if (!(integer(b,1,UINT32_MAX))) { return error(RM_FINITE_INVALID_INPUT); } double value = 0; int32_t code = fn(a,(uint32_t)b, &value, NULL); return number(code, value); }
#define PARAM_du double a, double b
#define ARGS_du a, b
#define TYPE_du "QBB$"
#define NAMES_du "a,b"
typedef int32_t (*Fn_ddu)(double, double, uint32_t, double *, rm_finite_error_detail *); static XLOPER12 *ddu(Fn_ddu fn, double a, double b, double c) { if (!(integer(c,1,UINT32_MAX))) { return error(RM_FINITE_INVALID_INPUT); } double value = 0; int32_t code = fn(a,b,(uint32_t)c, &value, NULL); return number(code, value); }
#define PARAM_ddu double a, double b, double c
#define ARGS_ddu a, b, c
#define TYPE_ddu "QBBB$"
#define NAMES_ddu "a,b,c"
typedef int32_t (*Fn_dduu)(double, double, uint32_t, uint32_t, double *, rm_finite_error_detail *); static XLOPER12 *dduu(Fn_dduu fn, double a, double b, double c, double d) { if (!(integer(c,1,UINT32_MAX) && integer(d,1,UINT32_MAX))) { return error(RM_FINITE_INVALID_INPUT); } double value = 0; int32_t code = fn(a,b,(uint32_t)c,(uint32_t)d, &value, NULL); return number(code, value); }
#define PARAM_dduu double a, double b, double c, double d
#define ARGS_dduu a, b, c, d
#define TYPE_dduu "QBBBB$"
#define NAMES_dduu "a,b,c,d"
typedef int32_t (*Fn_ddud)(double, double, uint32_t, double, double *, rm_finite_error_detail *); static XLOPER12 *ddud(Fn_ddud fn, double a, double b, double c, double d) { if (!(integer(c,1,UINT32_MAX))) { return error(RM_FINITE_INVALID_INPUT); } double value = 0; int32_t code = fn(a,b,(uint32_t)c,d, &value, NULL); return number(code, value); }
#define PARAM_ddud double a, double b, double c, double d
#define ARGS_ddud a, b, c, d
#define TYPE_ddud "QBBBB$"
#define NAMES_ddud "a,b,c,d"
typedef int32_t (*Fn_dddw)(double, double, double, int32_t, double *, rm_finite_error_detail *); static XLOPER12 *dddw(Fn_dddw fn, double a, double b, double c, double d) { if (!(integer(d,0,1))) { return error(RM_FINITE_INVALID_INPUT); } double value = 0; int32_t code = fn(a,b,c,(int32_t)d, &value, NULL); return number(code, value); }
#define PARAM_dddw double a, double b, double c, double d
#define ARGS_dddw a, b, c, d
#define TYPE_dddw "QBBBB$"
#define NAMES_dddw "a,b,c,d"
typedef int32_t (*Fn_ddw)(double, double, int32_t, double *, rm_finite_error_detail *); static XLOPER12 *ddw(Fn_ddw fn, double a, double b, double c) { if (!(integer(c,0,1))) { return error(RM_FINITE_INVALID_INPUT); } double value = 0; int32_t code = fn(a,b,(int32_t)c, &value, NULL); return number(code, value); }
#define PARAM_ddw double a, double b, double c
#define ARGS_ddw a, b, c
#define TYPE_ddw "QBBB$"
#define NAMES_ddw "a,b,c"
typedef int32_t (*Fn_ddddw)(double, double, double, double, int32_t, double *, rm_finite_error_detail *); static XLOPER12 *ddddw(Fn_ddddw fn, double a, double b, double c, double d, double e) { if (!(integer(e,0,1))) { return error(RM_FINITE_INVALID_INPUT); } double value = 0; int32_t code = fn(a,b,c,d,(int32_t)e, &value, NULL); return number(code, value); }
#define PARAM_ddddw double a, double b, double c, double d, double e
#define ARGS_ddddw a, b, c, d, e
#define TYPE_ddddw "QBBBBB$"
#define NAMES_ddddw "a,b,c,d,e"
typedef int32_t (*Fn_dudddw)(double, uint32_t, double, double, double, int32_t, double *, rm_finite_error_detail *); static XLOPER12 *dudddw(Fn_dudddw fn, double a, double b, double c, double d, double e, double f) { if (!(integer(b,1,UINT32_MAX) && integer(f,0,1))) { return error(RM_FINITE_INVALID_INPUT); } double value = 0; int32_t code = fn(a,(uint32_t)b,c,d,e,(int32_t)f, &value, NULL); return number(code, value); }
#define PARAM_dudddw double a, double b, double c, double d, double e, double f
#define ARGS_dudddw a, b, c, d, e, f
#define TYPE_dudddw "QBBBBBB$"
#define NAMES_dudddw "a,b,c,d,e,f"
typedef struct { double *x; double *y; double *out; double *work; size_t count; } Arrays;
static int32_t copy_slice(const XLOPER12 *value, size_t expected, double **out, size_t *length) {
    if ((value->xltype & ~(uint32_t)xlbitXLFree) != xltypeMulti || value->val.array.rows < 0 || value->val.array.columns < 0) { return RM_FINITE_LENGTH_MISMATCH; }
    size_t count = (size_t)value->val.array.rows * (size_t)value->val.array.columns;
    if (count > 1048576 || (expected != 0 && count != expected) || value->val.array.lparray == NULL) { return RM_FINITE_LENGTH_MISMATCH; }
    *out = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, (count + 1) * sizeof(double));
    if (*out == NULL) { return RM_FINITE_UNKNOWN_ERROR; }
    for (size_t i = 0; i < count; ++i) {
        const XLOPER12 *cell = &value->val.array.lparray[i];
        if (cell->xltype != xltypeNum) { return RM_FINITE_UNKNOWN_ERROR; }
        (*out)[i] = cell->val.num;
    }
    *length = count; return RM_FINITE_OK;
}
static int32_t slice(XLOPER12 *input, size_t expected, double **out, size_t *length) {
    XLOPER12 coerced = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || Excel12v(xlCoerce, &coerced, 2, args) != xlretSuccess) { return RM_FINITE_UNKNOWN_ERROR; }
    int32_t code = copy_slice(&coerced, expected, out, length);
    if ((coerced.xltype & xlbitXLFree) != 0) { XLOPER12 *release[] = {&coerced}; (void)Excel12v(xlFree, NULL, 1, release); }
    return code;
}
static int32_t arrays(Arrays *v, XLOPER12 *a, size_t nx, XLOPER12 *b, size_t ny, size_t output, size_t work) {
    if (output > 1048576 || work > 3145728) { return RM_FINITE_INVALID_INPUT; }
    int32_t code = slice(a, nx, &v->x, &v->count);
    size_t ignored = 0;
    if (code == 0 && b != NULL) { code = slice(b, ny, &v->y, &ignored); }
    v->out = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, (output + work + 1) * sizeof(double));
    if (v->out == NULL) { return RM_FINITE_UNKNOWN_ERROR; }
    v->work = v->out + output; return code;
}
static XLOPER12 *array_result(Arrays *v, int32_t code, size_t count, size_t columns) {
    if (code == 0 && columns > 0) {
        XLOPER12 *next = cells == NULL ? HeapAlloc(GetProcessHeap(), 0, count * sizeof(*cells)) : HeapReAlloc(GetProcessHeap(), 0, cells, count * sizeof(*cells));
        if (next == NULL) { code = RM_FINITE_UNKNOWN_ERROR; }
        else { cells = next; for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = v->out[i]; } }
    }
    (void)number(code, code == 0 ? v->out[0] : 0);
    if (code == 0 && columns > 0) { result.xltype = xltypeMulti; result.val.array.lparray = cells; result.val.array.rows = (int32_t)(count / columns); result.val.array.columns = (int32_t)columns; }
    if (v->x != NULL) { (void)HeapFree(GetProcessHeap(), 0, v->x); }
    if (v->y != NULL) { (void)HeapFree(GetProcessHeap(), 0, v->y); }
    if (v->out != NULL) { (void)HeapFree(GetProcessHeap(), 0, v->out); }
    return &result;
}
typedef int32_t (*Fn_npv)(double,const double *,size_t,double *,rm_finite_error_detail *); static XLOPER12 *npv(Fn_npv fn, double a, XLOPER12 *b) { if (!(1)) { return error(RM_FINITE_INVALID_INPUT); } Arrays v = {0}; int32_t code = arrays(&v,b,0,NULL,0,1,0); if (code == 0) { code = fn(a,v.x,v.count,v.out,NULL); } return array_result(&v,code,1,0);
}
#define PARAM_npv double a, XLOPER12 *b
#define ARGS_npv a,b
#define TYPE_npv "QBQ$"
#define NAMES_npv "a,b"
typedef int32_t (*Fn_irr)(const double *,size_t,double *,rm_finite_error_detail *); static XLOPER12 *irr(Fn_irr fn, XLOPER12 *a) { if (!(1)) { return error(RM_FINITE_INVALID_INPUT); } Arrays v = {0}; int32_t code = arrays(&v,a,0,NULL,0,1,0); if (code == 0) { code = fn(v.x,v.count,v.out,NULL); } return array_result(&v,code,1,0);
}
#define PARAM_irr XLOPER12 *a
#define ARGS_irr a
#define TYPE_irr "QQ$"
#define NAMES_irr "a"
typedef int32_t (*Fn_mirr)(const double *,size_t,double,double,double *,rm_finite_error_detail *); static XLOPER12 *mirr(Fn_mirr fn, XLOPER12 *a, double b, double c) { if (!(1)) { return error(RM_FINITE_INVALID_INPUT); } Arrays v = {0}; int32_t code = arrays(&v,a,0,NULL,0,1,0); if (code == 0) { code = fn(v.x,v.count,b,c,v.out,NULL); } return array_result(&v,code,1,0);
}
#define PARAM_mirr XLOPER12 *a, double b, double c
#define ARGS_mirr a,b,c
#define TYPE_mirr "QQBB$"
#define NAMES_mirr "a,b,c"
typedef int32_t (*Fn_inverse)(size_t,const double *,double *,double *,rm_finite_error_detail *); static XLOPER12 *inverse(Fn_inverse fn, double a, XLOPER12 *b) { if (!(integer(a,1,1048576))) { return error(RM_FINITE_INVALID_INPUT); } size_t n = (size_t)a; Arrays v = {0}; int32_t code = arrays(&v,b,n*n,NULL,0,n*n,n*n); if (code == 0) { code = fn(n,v.x,v.out,v.work,NULL); } return array_result(&v,code,n*n,n);
}
#define PARAM_inverse double a, XLOPER12 *b
#define ARGS_inverse a,b
#define TYPE_inverse "QBQ$"
#define NAMES_inverse "a,b"
typedef int32_t (*Fn_fundamental_matrix)(size_t,const double *,double *,double *,rm_finite_error_detail *); static XLOPER12 *fundamental_matrix(Fn_fundamental_matrix fn, double a, XLOPER12 *b) { if (!(integer(a,1,1048576))) { return error(RM_FINITE_INVALID_INPUT); } size_t n = (size_t)a; Arrays v = {0}; int32_t code = arrays(&v,b,n*n,NULL,0,n*n,2*n*n); if (code == 0) { code = fn(n,v.x,v.out,v.work,NULL); } return array_result(&v,code,n*n,n);
}
#define PARAM_fundamental_matrix double a, XLOPER12 *b
#define ARGS_fundamental_matrix a,b
#define TYPE_fundamental_matrix "QBQ$"
#define NAMES_fundamental_matrix "a,b"
typedef int32_t (*Fn_expected_steps)(size_t,const double *,double *,double *,rm_finite_error_detail *); static XLOPER12 *expected_steps(Fn_expected_steps fn, double a, XLOPER12 *b) { if (!(integer(a,1,1048576))) { return error(RM_FINITE_INVALID_INPUT); } size_t n = (size_t)a; Arrays v = {0}; int32_t code = arrays(&v,b,n*n,NULL,0,n,2*n*n+n); if (code == 0) { code = fn(n,v.x,v.out,v.work,NULL); } return array_result(&v,code,n,1);
}
#define PARAM_expected_steps double a, XLOPER12 *b
#define ARGS_expected_steps a,b
#define TYPE_expected_steps "QBQ$"
#define NAMES_expected_steps "a,b"
typedef int32_t (*Fn_stationary_distribution)(size_t,const double *,double *,double *,rm_finite_error_detail *); static XLOPER12 *stationary_distribution(Fn_stationary_distribution fn, double a, XLOPER12 *b) { if (!(integer(a,1,1048576))) { return error(RM_FINITE_INVALID_INPUT); } size_t n = (size_t)a; Arrays v = {0}; int32_t code = arrays(&v,b,n*n,NULL,0,n,2*n*n+n); if (code == 0) { code = fn(n,v.x,v.out,v.work,NULL); } return array_result(&v,code,n,1);
}
#define PARAM_stationary_distribution double a, XLOPER12 *b
#define ARGS_stationary_distribution a,b
#define TYPE_stationary_distribution "QBQ$"
#define NAMES_stationary_distribution "a,b"
typedef int32_t (*Fn_determinant)(size_t,const double *,double *,double *,rm_finite_error_detail *); static XLOPER12 *determinant(Fn_determinant fn, double a, XLOPER12 *b) { if (!(integer(a,1,1048576))) { return error(RM_FINITE_INVALID_INPUT); } size_t n = (size_t)a; Arrays v = {0}; int32_t code = arrays(&v,b,n*n,NULL,0,1,n*n); if (code == 0) { code = fn(n,v.x,v.work,v.out,NULL); } return array_result(&v,code,1,0);
}
#define PARAM_determinant double a, XLOPER12 *b
#define ARGS_determinant a,b
#define TYPE_determinant "QBQ$"
#define NAMES_determinant "a,b"
typedef int32_t (*Fn_solve)(size_t,const double *,const double *,double *,double *,rm_finite_error_detail *); static XLOPER12 *solve(Fn_solve fn, double a, XLOPER12 *b, XLOPER12 *c) { if (!(integer(a,1,1048576))) { return error(RM_FINITE_INVALID_INPUT); } size_t n = (size_t)a; Arrays v = {0}; int32_t code = arrays(&v,b,n*n,c,n,n,n*n); if (code == 0) { code = fn(n,v.x,v.y,v.out,v.work,NULL); } return array_result(&v,code,n,1);
}
#define PARAM_solve double a, XLOPER12 *b, XLOPER12 *c
#define ARGS_solve a,b,c
#define TYPE_solve "QBQQ$"
#define NAMES_solve "a,b,c"
typedef int32_t (*Fn_is_row_stochastic)(size_t,const double *,double,int32_t *,rm_finite_error_detail *); static XLOPER12 *is_row_stochastic(Fn_is_row_stochastic fn, double a, XLOPER12 *b, double c) { if (!(integer(a,1,1048576))) { return error(RM_FINITE_INVALID_INPUT); } size_t n = (size_t)a; Arrays v = {0}; int32_t flag = 0; int32_t code = arrays(&v,b,n*n,NULL,0,1,0); if (code == 0) { code = fn(n,v.x,c,&flag,NULL); v.out[0] = (double)flag; } return array_result(&v,code,1,0);
}
#define PARAM_is_row_stochastic double a, XLOPER12 *b, double c
#define ARGS_is_row_stochastic a,b,c
#define TYPE_is_row_stochastic "QBQB$"
#define NAMES_is_row_stochastic "a,b,c"
typedef int32_t (*Fn_power)(size_t,const double *,uint32_t,double *,double *,rm_finite_error_detail *); static XLOPER12 *power(Fn_power fn, double a, XLOPER12 *b, double c) { if (!(integer(a,1,1048576) && integer(c,0,UINT32_MAX))) { return error(RM_FINITE_INVALID_INPUT); } size_t n = (size_t)a; Arrays v = {0}; int32_t code = arrays(&v,b,n*n,NULL,0,n*n,2*n*n); if (code == 0) { code = fn(n,v.x,(uint32_t)c,v.out,v.work,NULL); } return array_result(&v,code,n*n,n);
}
#define PARAM_power double a, XLOPER12 *b, double c
#define ARGS_power a,b,c
#define TYPE_power "QBQB$"
#define NAMES_power "a,b,c"
typedef int32_t (*Fn_distribution_after)(size_t,const double *,const double *,uint32_t,double *,double *,rm_finite_error_detail *); static XLOPER12 *distribution_after(Fn_distribution_after fn, double a, XLOPER12 *b, XLOPER12 *c, double d) { if (!(integer(a,1,1048576) && integer(d,0,UINT32_MAX))) { return error(RM_FINITE_INVALID_INPUT); } size_t n = (size_t)a; Arrays v = {0}; int32_t code = arrays(&v,b,n*n,c,n,n,n); if (code == 0) { code = fn(n,v.x,v.y,(uint32_t)d,v.out,v.work,NULL); } return array_result(&v,code,n,1);
}
#define PARAM_distribution_after double a, XLOPER12 *b, XLOPER12 *c, double d
#define ARGS_distribution_after a,b,c,d
#define TYPE_distribution_after "QBQQB$"
#define NAMES_distribution_after "a,b,c,d"
typedef int32_t (*Fn_add)(size_t,size_t,const double *,const double *,double *,rm_finite_error_detail *); static XLOPER12 *add(Fn_add fn, double a, double b, XLOPER12 *c, XLOPER12 *d) { if (!(integer(a,1,1048576) && integer(b,1,1048576))) { return error(RM_FINITE_INVALID_INPUT); } size_t n = (size_t)a; size_t m = (size_t)b; Arrays v = {0}; int32_t code = arrays(&v,c,n*m,d,n*m,n*m,0); if (code == 0) { code = fn(n,m,v.x,v.y,v.out,NULL); } return array_result(&v,code,n*m,m);
}
#define PARAM_add double a, double b, XLOPER12 *c, XLOPER12 *d
#define ARGS_add a,b,c,d
#define TYPE_add "QBBQQ$"
#define NAMES_add "a,b,c,d"
typedef int32_t (*Fn_absorption_probabilities)(size_t,size_t,const double *,const double *,double *,double *,rm_finite_error_detail *); static XLOPER12 *absorption_probabilities(Fn_absorption_probabilities fn, double a, double b, XLOPER12 *c, XLOPER12 *d) { if (!(integer(a,1,1048576) && integer(b,1,1048576))) { return error(RM_FINITE_INVALID_INPUT); } size_t n = (size_t)a; size_t m = (size_t)b; Arrays v = {0}; int32_t code = arrays(&v,c,n*n,d,n*m,n*m,3*n*n); if (code == 0) { code = fn(n,m,v.x,v.y,v.out,v.work,NULL); } return array_result(&v,code,n*m,m);
}
#define PARAM_absorption_probabilities double a, double b, XLOPER12 *c, XLOPER12 *d
#define ARGS_absorption_probabilities a,b,c,d
#define TYPE_absorption_probabilities "QBBQQ$"
#define NAMES_absorption_probabilities "a,b,c,d"
typedef int32_t (*Fn_multiply)(size_t,size_t,size_t,const double *,const double *,double *,rm_finite_error_detail *); static XLOPER12 *multiply(Fn_multiply fn, double a, double b, double c, XLOPER12 *d, XLOPER12 *e) { if (!(integer(a,1,1048576) && integer(b,1,1048576) && integer(c,1,1048576))) { return error(RM_FINITE_INVALID_INPUT); } size_t n = (size_t)a; size_t m = (size_t)b; size_t p = (size_t)c; Arrays v = {0}; int32_t code = arrays(&v,d,n*m,e,m*p,n*p,0); if (code == 0) { code = fn(n,m,p,v.x,v.y,v.out,NULL); } return array_result(&v,code,n*p,p);
}
#define PARAM_multiply double a, double b, double c, XLOPER12 *d, XLOPER12 *e
#define ARGS_multiply a,b,c,d,e
#define TYPE_multiply "QBBBQQ$"
#define NAMES_multiply "a,b,c,d,e"
typedef struct { double value; double std_dev; int32_t note; } Measured;
/* Static storage for the note text of the last _U result (one thread, one result at a time). */
static _Thread_local XCHAR note_text[96];
static _Thread_local XLOPER12 u_cells[3];
static const char *note_prefix(int32_t note) {
    if ((note & 255) == RM_FINITE_NOTE_NEAR_LIMIT) { return "near_limit"; }
    if ((note & 255) == RM_FINITE_NOTE_UNAVAILABLE) { return "unavailable"; }
    return "";
}
static void set_note(int32_t note, const char *names) {
    const char *prefix = note_prefix(note);
    size_t len = 0;
    while (prefix[len] != '\0') { note_text[len + 1] = (unsigned char)prefix[len]; ++len; }
    int32_t position = note >= 256 ? (note >> 8) - 1 : -1;
    if (len > 0 && position >= 0) {
        note_text[len + 1] = ':'; note_text[len + 2] = ' '; len += 2;
        const char *name = names;
        for (int32_t i = 0; i < position && *name != '\0'; ++name) { if (*name == ',') { ++i; } }
        for (; *name != '\0' && *name != ',' && len < 90; ++name) { note_text[len + 1] = (unsigned char)*name; ++len; }
    }
    note_text[0] = (XCHAR)len;
}
/* One row: value, std_dev, note (empty, or the near_limit warning with the input name). */
static XLOPER12 *measured_row(int32_t code, const Measured *out, const char *names) {
    if (code != RM_FINITE_OK) { return error(code); }
    set_note(out->note, names);
    u_cells[0].xltype = xltypeNum; u_cells[0].val.num = out->value;
    u_cells[1].xltype = xltypeNum; u_cells[1].val.num = out->std_dev;
    u_cells[2].xltype = xltypeStr; u_cells[2].val.str = note_text;
    result.xltype = xltypeMulti; result.val.array.lparray = u_cells;
    result.val.array.rows = 1; result.val.array.columns = 3; return &result;
}
/* Bonds and day counts. Each shape checks the integer arguments, then calls the C function. */
typedef int32_t (*BondArray)(double, double, uint32_t, uint32_t, double, double, double, double *, rm_finite_error_detail *);
typedef int32_t (*BondYield)(double, double, double, uint32_t, uint32_t, double, double, double *, rm_finite_error_detail *);
typedef int32_t (*DayCount)(int32_t, uint32_t, uint32_t, int32_t, uint32_t, uint32_t, int32_t, int32_t, uint32_t, uint32_t, uint32_t, double *, int64_t *, rm_finite_error_detail *);
typedef int32_t (*DaysBetween)(int32_t, uint32_t, uint32_t, int32_t, uint32_t, uint32_t, int64_t *, rm_finite_error_detail *);
typedef int32_t (*LeapYear)(int32_t, int32_t *, rm_finite_error_detail *);
static _Thread_local XLOPER12 bond_cells[4];
static XLOPER12 *bond_row(int32_t code, const double *values, int32_t count) {
    if (code != RM_FINITE_OK) { return error(code); }
    for (int32_t i = 0; i < count; ++i) { bond_cells[i].xltype = xltypeNum; bond_cells[i].val.num = values[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = bond_cells;
    result.val.array.rows = 1; result.val.array.columns = count; return &result;
}
static int bond_integers(double frequency, double periods) {
    return integer(frequency, 1, UINT32_MAX) && integer(periods, 1, UINT32_MAX);
}
static XLOPER12 *bond_three(BondArray fn, double face, double coupon, double frequency, double periods, double redemption, double fraction, double yield) {
    double out[4] = {0};
    if (!bond_integers(frequency, periods)) { return error(RM_FINITE_INVALID_INPUT); }
    return bond_row(fn(face, coupon, (uint32_t)frequency, (uint32_t)periods, redemption, fraction, yield, out, NULL), out, 3);
}
static XLOPER12 *bond_four(BondArray fn, double face, double coupon, double frequency, double periods, double redemption, double fraction, double yield) {
    double out[4] = {0};
    if (!bond_integers(frequency, periods)) { return error(RM_FINITE_INVALID_INPUT); }
    return bond_row(fn(face, coupon, (uint32_t)frequency, (uint32_t)periods, redemption, fraction, yield, out, NULL), out, 4);
}
static XLOPER12 *bond_yield_value(BondYield fn, double dirty, double face, double coupon, double frequency, double periods, double redemption, double fraction) {
    double value = 0;
    if (!bond_integers(frequency, periods)) { return error(RM_FINITE_INVALID_INPUT); }
    const int32_t code = fn(dirty, face, coupon, (uint32_t)frequency, (uint32_t)periods, redemption, fraction, &value, NULL);
    return number(code, value);
}
static int date_integers(double year, double month, double day) {
    return integer(year, INT32_MIN, INT32_MAX) && integer(month, 0, UINT32_MAX) && integer(day, 0, UINT32_MAX);
}
static XLOPER12 *day_count(DayCount fn, double sy, double sm, double sd, double ey, double em, double ed, double convention, double ny, double nm, double nd, double frequency) {
    double value = 0;
    int64_t fraction[2] = {0, 0};
    if (!date_integers(sy, sm, sd) || !date_integers(ey, em, ed) || !date_integers(ny, nm, nd) || !integer(convention, INT32_MIN, INT32_MAX) || !integer(frequency, 0, UINT32_MAX)) { return error(RM_FINITE_INVALID_INPUT); }
    const int32_t code = fn((int32_t)sy, (uint32_t)sm, (uint32_t)sd, (int32_t)ey, (uint32_t)em, (uint32_t)ed, (int32_t)convention, (int32_t)ny, (uint32_t)nm, (uint32_t)nd, (uint32_t)frequency, &value, fraction, NULL);
    return number(code, value);
}
static XLOPER12 *date_diff(DaysBetween fn, double sy, double sm, double sd, double ey, double em, double ed) {
    int64_t days = 0;
    if (!date_integers(sy, sm, sd) || !date_integers(ey, em, ed)) { return error(RM_FINITE_INVALID_INPUT); }
    int32_t code = fn((int32_t)sy, (uint32_t)sm, (uint32_t)sd, (int32_t)ey, (uint32_t)em, (uint32_t)ed, &days, NULL);
    return number(code, (double)days);
}
static XLOPER12 *leap_year(LeapYear fn, double year) {
    int32_t flag = 0;
    if (!integer(year, INT32_MIN, INT32_MAX)) { return error(RM_FINITE_INVALID_INPUT); }
    int32_t code = fn((int32_t)year, &flag, NULL);
    return number(code, (double)flag);
}
#define PARAM_bond_three double a, double b, double c, double d, double e, double f, double g
#define PARAM_bond_four PARAM_bond_three
#define PARAM_bond_yield_value PARAM_bond_three
#define ARGS_bond_three a, b, c, d, e, f, g
#define ARGS_bond_four ARGS_bond_three
#define ARGS_bond_yield_value ARGS_bond_three
#define PARAM_day_count double a, double b, double c, double d, double e, double f, double g, double h, double i, double j, double k
#define ARGS_day_count a, b, c, d, e, f, g, h, i, j, k
#define PARAM_date_diff double a, double b, double c, double d, double e, double f
#define ARGS_date_diff a, b, c, d, e, f
#define PARAM_leap_year double a
#define ARGS_leap_year a
typedef int32_t (*LpSolve)(int32_t, size_t, size_t, const double *, const double *, const int32_t *, const double *, int32_t *, double *, double *, double *, double *, double *, rm_finite_error_detail *);
typedef int32_t (*LpExact)(int32_t, size_t, size_t, const int64_t *, const int64_t *, const int64_t *, const int64_t *, const int32_t *, const int64_t *, const int64_t *, int32_t *, const rm_finite_lp_exact_out *, rm_finite_error_detail *);
enum { LP_LIMIT = 64, LP_MAX_CELLS = 2 + 4 * LP_LIMIT + 2 * LP_LIMIT };
static int lp_sizes(double sense, double n, double m) {
    return integer(sense, 0, 1) && integer(n, 1, LP_LIMIT) && integer(m, 1, LP_LIMIT);
}
/* Result of one LP call: a column of status, objective and the parts, or only the status; `columns` is 1 or 2. */
static XLOPER12 *lp_column(const double *values, size_t count, size_t columns) {
    XLOPER12 *next = cells == NULL ? HeapAlloc(GetProcessHeap(), 0, count * sizeof(*cells)) : HeapReAlloc(GetProcessHeap(), 0, cells, count * sizeof(*cells));
    if (next == NULL) { return error(RM_FINITE_UNKNOWN_ERROR); }
    cells = next;
    for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = (int32_t)(count / columns); result.val.array.columns = (int32_t)columns;
    return &result;
}
static void lp_release(double *const *slices, size_t count) {
    for (size_t i = 0; i < count; ++i) { if (slices[i] != NULL) { (void)HeapFree(GetProcessHeap(), 0, slices[i]); } }
}
static int32_t lp_relations(const double *values, size_t m, int32_t *out) {
    for (size_t i = 0; i < m; ++i) {
        if (!integer(values[i], -1, 1)) { return RM_FINITE_INVALID_INPUT; }
        out[i] = (int32_t)values[i];
    }
    return RM_FINITE_OK;
}
static XLOPER12 *lp(LpSolve fn, double sense, double n_value, double m_value, XLOPER12 *c, XLOPER12 *a, XLOPER12 *rel, XLOPER12 *b) {
    if (!lp_sizes(sense, n_value, m_value)) { return error(RM_FINITE_INVALID_INPUT); }
    size_t n = (size_t)n_value; size_t m = (size_t)m_value;
    double *in[4] = {NULL, NULL, NULL, NULL}; size_t ignored = 0;
    int32_t code = slice(c, n, &in[0], &ignored);
    if (code == 0) { code = slice(a, n * m, &in[1], &ignored); }
    if (code == 0) { code = slice(rel, m, &in[2], &ignored); }
    if (code == 0) { code = slice(b, m, &in[3], &ignored); }
    int32_t relations[LP_LIMIT] = {0};
    if (code == 0) { code = lp_relations(in[2], m, relations); }
    double out[LP_MAX_CELLS] = {0}; int32_t status = 0;
    double *x = out + 2; double *slack = x + n; double *dual = slack + m; double *reduced = dual + m;
    if (code == 0) { code = fn((int32_t)sense, n, m, in[0], in[1], relations, in[3], &status, x, out + 1, slack, dual, reduced, NULL); }
    lp_release(in, 4);
    if (code != RM_FINITE_OK) { return error(code); }
    out[0] = (double)status;
    return lp_column(out, status == 0 ? 2 + 2 * n + 2 * m : 1, 1);
}
static int32_t lp_fractions(XLOPER12 *input, size_t expected, int64_t *out) {
    double *values = NULL; size_t length = 0;
    int32_t code = slice(input, expected, &values, &length);
    for (size_t i = 0; code == 0 && i < length; ++i) {
        if (!integer(values[i], -9007199254740992.0, 9007199254740992.0)) { code = RM_FINITE_INVALID_INPUT; }
        else { out[i] = (int64_t)values[i]; }
    }
    if (values != NULL) { (void)HeapFree(GetProcessHeap(), 0, values); }
    return code;
}
static XLOPER12 *lp_exact(LpExact fn, double sense, double n_value, double m_value, XLOPER12 *c_num, XLOPER12 *c_den, XLOPER12 *a_num, XLOPER12 *a_den, XLOPER12 *rel, XLOPER12 *b_num, XLOPER12 *b_den) {
    if (!lp_sizes(sense, n_value, m_value)) { return error(RM_FINITE_INVALID_INPUT); }
    size_t n = (size_t)n_value; size_t m = (size_t)m_value;
    int64_t cn[LP_LIMIT] = {0}; int64_t cd[LP_LIMIT] = {0}; int64_t bn[LP_LIMIT] = {0}; int64_t bd[LP_LIMIT] = {0};
    static _Thread_local int64_t an[LP_LIMIT * LP_LIMIT]; static _Thread_local int64_t ad[LP_LIMIT * LP_LIMIT];
    int32_t code = lp_fractions(c_num, n, cn);
    if (code == 0) { code = lp_fractions(c_den, n, cd); }
    if (code == 0) { code = lp_fractions(a_num, n * m, an); }
    if (code == 0) { code = lp_fractions(a_den, n * m, ad); }
    if (code == 0) { code = lp_fractions(b_num, m, bn); }
    if (code == 0) { code = lp_fractions(b_den, m, bd); }
    double *rv = NULL; size_t ignored = 0; int32_t relations[LP_LIMIT] = {0};
    if (code == 0) { code = slice(rel, m, &rv, &ignored); }
    if (code == 0) { code = lp_relations(rv, m, relations); }
    lp_release(&rv, 1);
    int64_t num[LP_MAX_CELLS] = {0}; int64_t den[LP_MAX_CELLS] = {0}; int32_t status = 0;
    const rm_finite_lp_exact_out parts = {
        .x_num = num + 2, .x_den = den + 2, .objective_num = num + 1, .objective_den = den + 1,
        .slack_num = num + 2 + n, .slack_den = den + 2 + n, .dual_num = num + 2 + n + m, .dual_den = den + 2 + n + m,
        .reduced_cost_num = num + 2 + n + 2 * m, .reduced_cost_den = den + 2 + n + 2 * m};
    if (code == 0) { code = fn((int32_t)sense, n, m, cn, cd, an, ad, relations, bn, bd, &status, &parts, NULL); }
    if (code != RM_FINITE_OK) { return error(code); }
    size_t rows = status == 0 ? 2 + 2 * n + 2 * m : 1;
    double values[2 * LP_MAX_CELLS] = {0};
    values[0] = (double)status; values[1] = 0;
    for (size_t i = 1; i < rows; ++i) { values[2 * i] = (double)num[i]; values[2 * i + 1] = (double)den[i]; }
    return lp_column(values, 2 * rows, 2);
}
#define PARAM_lp double a, double b, double c, XLOPER12 *d, XLOPER12 *e, XLOPER12 *f, XLOPER12 *g
#define ARGS_lp a, b, c, d, e, f, g
#define PARAM_lp_exact double a, double b, double c, XLOPER12 *d, XLOPER12 *e, XLOPER12 *f, XLOPER12 *g, XLOPER12 *h, XLOPER12 *i, XLOPER12 *j
#define ARGS_lp_exact a, b, c, d, e, f, g, h, i, j
#include "udf_u.h"
#define PARAM_three double rate, double nper, double principal
#define PARAM_schedule PARAM_three
#define PARAM_four PARAM_three, double k
#define ARGS_three rate, nper, principal
#define ARGS_schedule ARGS_three
#define ARGS_four ARGS_three, k
#define UDF(fn, id, shape, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(PARAM_##shape); \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(PARAM_##shape) { return shape(rm_finite_##fn, ARGS_##shape); }
#include "udf_list.h"
#undef UDF
#define TYPE_three "QBBB$"
#define TYPE_schedule TYPE_three
#define TYPE_four "QBBBB$"
#define NAMES_three "rate,nper,principal"
#define NAMES_schedule NAMES_three
#define NAMES_four "rate,nper,principal,k"
#define TYPE_bond_three "QBBBBBBB$"
#define TYPE_bond_four TYPE_bond_three
#define TYPE_bond_yield_value TYPE_bond_three
#define NAMES_bond_three "face,coupon_rate,frequency,periods,redemption,next_coupon_fraction,yield_rate"
#define NAMES_bond_four NAMES_bond_three
#define NAMES_bond_yield_value "dirty_price,face,coupon_rate,frequency,periods,redemption,next_coupon_fraction"
#define TYPE_day_count "QBBBBBBBBBBB$"
#define NAMES_day_count "start_year,start_month,start_day,end_year,end_month,end_day,convention,next_year,next_month,next_day,frequency"
#define TYPE_date_diff "QBBBBBB$"
#define NAMES_date_diff "start_year,start_month,start_day,end_year,end_month,end_day"
#define TYPE_lp "QBBBQQQQ$"
#define NAMES_lp "sense,n,m,c,a,relations,b"
#define TYPE_lp_exact "QBBBQQQQQQQ$"
#define NAMES_lp_exact "sense,n,m,c_num,c_den,a_num,a_den,relations,b_num,b_den"
#define TYPE_leap_year "QB$"
#define NAMES_leap_year "year"
static const struct { const char *procedure; const char *type; const char *name; const char *arguments; const char *help; } udfs[] = {
#define UDF(fn, id, shape, help) {"xll_" #fn, TYPE_##shape, "FINITEMATH." #id, NAMES_##shape, help},
#include "udf_list.h"
#undef UDF
    UDF_U_ROWS
};
static int register_udf(size_t index, XLOPER12 *module) {
    if (index >= sizeof(udfs) / sizeof(udfs[0])) { return 0; }
    XCHAR text[9][256] = {{0}};
    XLOPER12 values[9] = {0};
    XLOPER12 *args[10] = {module};
    const char *strings[] = {udfs[index].procedure, udfs[index].type, udfs[index].name, udfs[index].arguments, "", "ricemath finitemath", "", "", udfs[index].help};
    for (size_t i = 0; i < 9; ++i) {
        size_t len = 0;
        while (len < 255 && strings[i][len] != '\0') { text[i][len + 1] = (unsigned char)strings[i][len]; ++len; }
        text[i][0] = (XCHAR)len;
        values[i].xltype = xltypeStr; values[i].val.str = text[i];
        if (i == 4) { values[i].xltype = xltypeNum; values[i].val.num = 1; }
        args[i + 1] = &values[i];
    }
    XLOPER12 registered = {0};
    int status = Excel12v(xlfRegister, &registered, 10, args);
    int ok = status == xlretSuccess && (registered.xltype & ~(uint32_t)xlbitXLFree) == xltypeNum;
    if ((registered.xltype & xlbitXLFree) != 0) { XLOPER12 *release[] = {&registered}; (void)Excel12v(xlFree, NULL, 1, release); }
    return ok;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(XLOPER12 *action);
__declspec(dllexport) int WINAPI xlAutoOpen(void) {
    union { FARPROC raw; Callback callback; } address;
    address.raw = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (address.raw == NULL) { return 0; }
    excel = address.callback;
    XLOPER12 module = {0};
    if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof(udfs) / sizeof(udfs[0]); ++i) { if (!register_udf(i, &module)) { ok = 0; break; } }
    XLOPER12 *release[] = {&module}; (void)Excel12v(xlFree, NULL, 1, release);
    return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void) { if (cells != NULL) { (void)HeapFree(GetProcessHeap(), 0, cells); cells = NULL; } return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(XLOPER12 *action) {
    XLOPER12 coerced = {0};
    XLOPER12 type = {.val.w = xltypeInt, .xltype = xltypeInt};
    XLOPER12 *args[] = {action, &type};
    if (excel == NULL || action == NULL || Excel12v(xlCoerce, &coerced, 2, args) != xlretSuccess) { return error(RM_FINITE_UNKNOWN_ERROR); }
    int valid = (coerced.xltype & ~(uint32_t)xlbitXLFree) == xltypeInt && coerced.val.w == 1;
    if ((coerced.xltype & xlbitXLFree) != 0) { XLOPER12 *release[] = {&coerced}; (void)Excel12v(xlFree, NULL, 1, release); }
    if (!valid) { return error(RM_FINITE_UNKNOWN_ERROR); }
    static XCHAR title[] = {19, 'r','i','c','e','m','a','t','h',' ','f','i','n','i','t','e','m','a','t','h'};
    result.xltype = xltypeStr; result.val.str = title; return &result;
}
