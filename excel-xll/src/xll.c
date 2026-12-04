#include "xll_abi.h"
#include "ricemath_fluidfittings.h"
#include <windows.h> // NOLINT(misc-include-cleaner): Windows umbrella supplies API prerequisites.
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <wchar.h>

#define WIDE_INNER(text) L ## text
#define WIDE(text) WIDE_INNER(text)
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
#define SHAPE_S3(fn) \
    __declspec(dllexport) XLOPER12 *xll_ ## fn(double a, double b, double c); \
    XLOPER12 *xll_ ## fn(double a, double b, double c) { \
        double value = 0; int32_t status = rm_fluidfittings_ ## fn(a, b, c, &value, NULL); \
        return finish(status, value); }
#define SHAPE_S4(fn) \
    __declspec(dllexport) XLOPER12 *xll_ ## fn(double a, double b, double c, double d); \
    XLOPER12 *xll_ ## fn(double a, double b, double c, double d) { \
        double value = 0; int32_t status = rm_fluidfittings_ ## fn(a, b, c, d, &value, NULL); \
        return finish(status, value); }
#define UDF(fn, id, shape, help) SHAPE_ ## shape(fn)
#include "udf_list.h"
#undef UDF
static const struct { const XCHAR *procedure, *name, *type, *help; } rows[] = {
#define UDF(fn, id, shape, help) {L"xll_" WIDE(#fn), L"FLUIDFITTINGS." WIDE(#id), TYPE_ ## shape, WIDE(help)},
#include "udf_list.h"
#undef UDF
};
static int string(XLOPER12 *value, XCHAR buffer[256], const XCHAR *text) {
    size_t length = wcslen(text);
    if (length > 255) { return 0; }
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = text[i]; }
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
    for (size_t row = 0; row < sizeof rows / sizeof rows[0] && ok != 0; ++row) {
        XLOPER12 values[10] = {0}; XLOPER12 *args[10]; XCHAR buffers[10][256];
        const XCHAR *texts[10] = {L"", rows[row].procedure, rows[row].type, rows[row].name,
            L"", L"", L"ricemath fluidfittings", L"", L"", rows[row].help};
        for (size_t i = 0; i < 10; ++i) {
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
