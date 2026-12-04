#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_fluidfittings.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdint.h>
#include <wchar.h>

#define WIDE_INNER(text) L ## text
#define WIDE(text) WIDE_INNER(text)
#define TYPE_S0 L"Q$"
#define TYPE_S1 L"QB$"
#define TYPE_S2 L"QBB$"
#define TYPE_S5 L"QBBBBB$"
#define TYPE_E4 L"QBBBB$"
#define TYPE_E7 L"QBBBBBBB$"
#define TYPE_S3 L"QBBB$"
#define TYPE_S4 L"QBBBB$"
typedef int (WINAPI *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
static ExcelCallback callback;
static _Thread_local XLOPER12 result;
static XLOPER12 *finish(int32_t status, double value) {
    if (status == RM_FLUIDFITTINGS_OK) { result.xltype = xltypeNum; result.val.num = value; }
    else {
        int32_t kind = status & 255;
        result.xltype = xltypeErr;
        result.val.err = kind == RM_FLUIDFITTINGS_INVALID_INPUT || kind == RM_FLUIDFITTINGS_NO_VALUE
            ? xlerrNum : xlerrValue;
    }
    return &result;
}
/* Bound before conversion: NaN, infinities and fractions map to an invalid code. */
static int32_t enum_code(double value, int32_t maximum) {
    if (!(value >= 0 && value <= maximum)) { return -1; }
    int32_t code = (int32_t)value;
    return value == code ? code : -1;
}
#define PARAMS0 void
#define VALUES0 &value, NULL
#define PARAMS1 double a
#define VALUES1 a, &value, NULL
#define PARAMS2 double a, double b
#define VALUES2 a, b, &value, NULL
#define PARAMS3 double a, double b, double c
#define VALUES3 a, b, c, &value, NULL
#define PARAMS4 double a, double b, double c, double d
#define VALUES4 a, b, c, d, &value, NULL
#define PARAMS5 double a, double b, double c, double d, double e
#define VALUES5 a, b, c, d, e, &value, NULL
#define PARAMS7 double a, double b, double c, double d, double e, double f, double g
#define VALUES7 a, b, c, d, e, f, g, &value, NULL
#define VALUESE4 a, b, c, enum_code(d, 2), &value, NULL
#define VALUESE7 enum_code(a, 5), b, c, d, e, f, g, &value, NULL
#define DEFINE_UDF(fn, n, values) \
    __declspec(dllexport) XLOPER12 *xll_ ## fn(PARAMS ## n); \
    XLOPER12 *xll_ ## fn(PARAMS ## n) { \
        double value = 0; int32_t status = rm_fluidfittings_ ## fn(values); \
        return finish(status, value); }
#define SHAPE_S0(fn) DEFINE_UDF(fn, 0, VALUES0)
#define SHAPE_S1(fn) DEFINE_UDF(fn, 1, VALUES1)
#define SHAPE_S2(fn) DEFINE_UDF(fn, 2, VALUES2)
#define SHAPE_S3(fn) DEFINE_UDF(fn, 3, VALUES3)
#define SHAPE_S4(fn) DEFINE_UDF(fn, 4, VALUES4)
#define SHAPE_S5(fn) DEFINE_UDF(fn, 5, VALUES5)
#define SHAPE_E4(fn) DEFINE_UDF(fn, 4, VALUESE4)
#define SHAPE_E7(fn) DEFINE_UDF(fn, 7, VALUESE7)
#define UDF(fn, id, shape, help) SHAPE_ ## shape(fn)
#include "udf_list.h"
#undef UDF
static const struct { const XCHAR *procedure, *name, *type, *help; } rows[] = {
#define UDF(fn, id, shape, help) {L"xll_" WIDE(#fn), L"FLUIDFITTINGS." WIDE(#id), TYPE_ ## shape, WIDE(help)},
#include "udf_list.h"
#undef UDF
};
static int string(XLOPER12 *value, XCHAR buffer[256], const XCHAR *text) {
    uint64_t length = wcslen(text);
    if (length > 255) { return 0; }
    for (uint64_t i = 0; i < length; ++i) { buffer[i + 1] = text[i]; }
    buffer[0] = (XCHAR)length; value->xltype = xltypeStr; value->val.str = buffer;
    return 1;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
int WINAPI xlAutoOpen(void) {
    union { FARPROC raw; ExcelCallback call; } address;
    address.raw = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    callback = address.call;
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0}; XLOPER12 registered = {0};
    if (callback(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = 1;
    for (uint64_t row = 0; row < sizeof rows / sizeof rows[0] && ok != 0; ++row) {
        XLOPER12 values[10] = {0}; XLOPER12 *args[10]; XCHAR buffers[10][256];
        const XCHAR *texts[10] = {L"", rows[row].procedure, rows[row].type, rows[row].name,
            L"", L"", L"ricemath fluidfittings", L"", L"", rows[row].help};
        for (uint64_t i = 0; i < 10; ++i) {
            if (string(&values[i], buffers[i], texts[i]) == 0) { ok = 0; }
            args[i] = &values[i];
        }
        *args[0] = module; *args[5] = (XLOPER12){.val.num = 1, .xltype = xltypeNum};
        if (ok != 0 && (callback(xlfRegister, 10, args, &registered) != xlretSuccess ||
            registered.xltype != xltypeNum)) { ok = 0; }
    }
    XLOPER12 *release[] = {&module};
    if (callback(xlFree, 1, release, NULL) != xlretSuccess) { ok = 0; }
    return ok;
}
int WINAPI xlAutoClose(void) { return 1; }
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action != NULL && ((action->xltype == xltypeInt && action->val.w == 1) ||
        (action->xltype == xltypeNum && action->val.num == 1))) {
        (void)string(&result, name, L"ricemath fluidfittings"); return &result;
    }
    return finish(RM_FLUIDFITTINGS_UNKNOWN_ERROR, 0);
}
