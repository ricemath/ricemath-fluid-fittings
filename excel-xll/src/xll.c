#include "xll_abi.h"
#include "ricemath_fluidfittings.h"
#include "ricemath_fluid_fittings_uncertain.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdint.h>
#include <string.h>
#include <wchar.h>

#define WIDE_INNER(text) L ## text
#define WIDE(text) WIDE_INNER(text)
#define TYPE_S0 L"Q$"
#define TYPE_S1 L"QB$"
#define TYPE_S2 L"QBB$"
#define TYPE_S5 L"QBBBBB$"
#define TYPE_E4 L"QBBBB$"
#define TYPE_E7 L"QBBBBBBB$"
#define TYPE_U1 L"QBB$"
#define TYPE_U2 L"QBBBB$"
#define TYPE_U3 L"QBBBBBB$"
#define TYPE_U4 L"QBBBBBBBB$"
#define TYPE_U5 L"QBBBBBBBBBB$"
#define TYPE_T3 L"QBBBBBBB$"
#define TYPE_M6 L"QBBBBBBBBBBBBB$"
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
/* Excel strings have a length prefix; the version bytes are ASCII. */
__declspec(dllexport) XLOPER12 *xll_version(void);
XLOPER12 *xll_version(void) {
    static _Thread_local XCHAR text[256];
    const char *version = rm_fluidfittings_version();
    size_t length = strlen(version);
    if (length > 255) { return finish(RM_FLUIDFITTINGS_UNKNOWN_ERROR, 0); }
    for (size_t i = 0; i < length; ++i) { text[i + 1] = (XCHAR)(unsigned char)version[i]; }
    text[0] = (XCHAR)length;
    result.xltype = xltypeStr; result.val.str = text;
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
/* The _U functions: one row of value, std_dev and note. The note is empty, or the text of the
 * near_limit warning with the 1-based position of the input. An unavailable output has #N/A in
 * the first two cells and the reason in the note cell. A refused call is one error value. */
static void note_cell(XLOPER12 *cell, XCHAR buffer[256], int32_t note) {
    uint64_t length = 0;
    cell->xltype = xltypeStr; cell->val.str = buffer;
    if (note != 0) {
        const char *text = rm_fluid_fittings_note_text(note);
        while (length < 200 && text[length] != '\0') { buffer[length + 1] = (XCHAR)(unsigned char)text[length]; ++length; }
        int32_t position = note / 256;
        if (position > 0 && position < 100) {
            const char *tail = " (input ";
            for (uint64_t i = 0; tail[i] != '\0'; ++i) { buffer[length + 1] = (XCHAR)(unsigned char)tail[i]; ++length; }
            if (position >= 10) { buffer[length + 1] = (XCHAR)('0' + position / 10); ++length; }
            buffer[length + 1] = (XCHAR)('0' + position % 10); ++length;
            buffer[length + 1] = (XCHAR)')'; ++length;
        }
    }
    buffer[0] = (XCHAR)length;
}
static XLOPER12 *finish_u(int32_t status, const rm_measured_out *out) {
    static _Thread_local XLOPER12 cells[3];
    static _Thread_local XCHAR text[256];
    if (status != RM_FLUIDFITTINGS_OK) { return finish(status, 0); }
    int unavailable = (out->note & 255) == RM_FLUID_FITTINGS_NOTE_UNAVAILABLE;
    for (uint64_t i = 0; i < 2; ++i) {
        cells[i].xltype = unavailable ? xltypeErr : xltypeNum;
        if (unavailable) { cells[i].val.err = xlerrNA; }
        else { cells[i].val.num = i == 0 ? out->value : out->std_dev; }
    }
    note_cell(&cells[2], text, out->note);
    result.xltype = xltypeMulti;
    result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = 3;
    return &result;
}
#define PU_2 double a0, double a1
#define AU_2 a0, a1
#define PU_4 double a0, double a1, double a2, double a3
#define AU_4 a0, a1, a2, a3
#define PU_6 PU_4, double a4, double a5
#define AU_6 AU_4, a4, a5
#define PU_7 PU_6, double a6
#define AU_7 AU_6, a6
#define PU_8 PU_6, double a6, double a7
#define AU_8 AU_6, a6, a7
#define PU_10 PU_8, double a8, double a9
#define AU_10 AU_8, a8, a9
#define PU_13 PU_10, double a10, double a11, double a12
#define AU_13 AU_10, a10, a11, a12
#define CALL_PLAIN(fn, n) rm_fluidfittings_ ## fn ## _propagate(a, a + (n), NULL, &out.value, &out.std_dev, &out.note, NULL, &detail)
#define CALL_TAPS(fn, n) rm_fluidfittings_ ## fn ## _propagate(a, a + (n) + 1, enum_code(a[n], 2), NULL, &out.value, &out.std_dev, &out.note, NULL, &detail)
#define CALL_METER(fn, n) rm_fluidfittings_ ## fn ## _propagate(enum_code(a[0], 5), a + 1, a + (n) + 1, NULL, &out.value, &out.std_dev, &out.note, NULL, &detail)
#define DEFINE_UDFU(fn, total, call) \
    __declspec(dllexport) XLOPER12 *xll_ ## fn ## _u(PU_ ## total); \
    XLOPER12 *xll_ ## fn ## _u(PU_ ## total) { \
        const double a[total] = {AU_ ## total}; rm_measured_out out = {0, 0, 0}; \
        rm_fluidfittings_error_detail detail = {0}; \
        int32_t status = call; return finish_u(status, &out); }
#define SHAPEU_U1(fn) DEFINE_UDFU(fn, 2, CALL_PLAIN(fn, 1))
#define SHAPEU_U2(fn) DEFINE_UDFU(fn, 4, CALL_PLAIN(fn, 2))
#define SHAPEU_U3(fn) DEFINE_UDFU(fn, 6, CALL_PLAIN(fn, 3))
#define SHAPEU_U4(fn) DEFINE_UDFU(fn, 8, CALL_PLAIN(fn, 4))
#define SHAPEU_U5(fn) DEFINE_UDFU(fn, 10, CALL_PLAIN(fn, 5))
#define SHAPEU_T3(fn) DEFINE_UDFU(fn, 7, CALL_TAPS(fn, 3))
#define SHAPEU_M6(fn) DEFINE_UDFU(fn, 13, CALL_METER(fn, 6))
#define UDFU(fn, id, shape, help) SHAPEU_ ## shape(fn)
#include "udf_list_u.h"
#undef UDFU
static const struct { const XCHAR *procedure, *name, *type, *help; } rows[] = {
    {L"xll_version", L"FLUIDFITTINGS.VERSION", TYPE_S0, L"Core library version as text."},
#define UDF(fn, id, shape, help) {L"xll_" WIDE(#fn), L"FLUIDFITTINGS." WIDE(#id), TYPE_ ## shape, WIDE(help)},
#include "udf_list.h"
#undef UDF
#define UDFU(fn, id, shape, help) {L"xll_" WIDE(#fn) L"_u", L"FLUIDFITTINGS." WIDE(#id) L"_U", TYPE_ ## shape, WIDE(help)},
#include "udf_list_u.h"
#undef UDFU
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
