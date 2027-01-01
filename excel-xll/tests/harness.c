#include "xll_abi.h"
#include "ricemath_fluidfittings.h"
#include <stdio.h>
#include <string.h>
#include <minwindef.h>
#include <stringapiset.h>
#include <winnls.h>
#include <errhandlingapi.h>
#include <libloaderapi.h>
#include <stdint.h>
#include <wchar.h>

static unsigned failures, registrations, frees;
#define WIDE_INNER(text) L ## text
#define WIDE(text) WIDE_INNER(text)
#define TYPE_S0 L"Q$"
#define TYPE_S1 L"QB$"
#define TYPE_S2 L"QBB$"
#define TYPE_S3 L"QBBB$"
#define TYPE_S4 L"QBBBB$"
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
static int reject_registration;
static const struct { const wchar_t *procedure, *name, *type; } rows[] = {
    {L"xll_version", L"FLUIDFITTINGS.VERSION", TYPE_S0},
#define UDF(fn, id, shape, help) {L"xll_" WIDE(#fn), L"FLUIDFITTINGS." WIDE(#id), TYPE_ ## shape},
#include "udf_list.h"
#undef UDF
#define UDFU(fn, id, shape, help) {L"xll_" WIDE(#fn) L"_u", L"FLUIDFITTINGS." WIDE(#id) L"_U", TYPE_ ## shape},
#include "udf_list_u.h"
#undef UDFU
};
static unsigned seen[sizeof rows / sizeof rows[0]];
static void check(int ok) { if (!ok) { ++failures; fprintf(stderr, "check failed\n"); } }
static int equal(const XLOPER12 *value, const wchar_t *text) {
    return value != NULL && value->xltype == xltypeStr && value->val.str != NULL &&
        (uint64_t)value->val.str[0] == wcslen(text) &&
        wmemcmp(value->val.str + 1, text, wcslen(text)) == 0;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR name[] = L"\013harness.xll";
    if (fn == xlGetName) { result->xltype = xltypeStr; result->val.str = name; return xlretSuccess; }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce && count == 2) { *result = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count < 10 || args == NULL) { ++failures; return 1; }
    if (reject_registration != 0) { return 1; }
    ++registrations;
    unsigned matches = 0;
    for (uint64_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (equal(args[1], rows[i].procedure)) {
            ++matches; ++seen[i]; check(equal(args[2], rows[i].type));
            check(equal(args[3], rows[i].name));
        }
    }
    check(matches == 1); check(equal(args[6], L"ricemath fluidfittings"));
    check(args[9]->xltype == xltypeStr && args[9]->val.str[0] > 0);
    result->xltype = xltypeNum; result->val.num = (double)registrations;
    return xlretSuccess;
}
static int same_bits(double a, double b) {
    uint64_t left = 0; uint64_t right = 0;
    memcpy(&left, &a, sizeof left); memcpy(&right, &b, sizeof right);
    return left == right;
}
#define TEST3(fn, a, b, c) do { \
    union { FARPROC raw; XLOPER12 *(*call)(double, double, double); } proc; \
    proc.raw = GetProcAddress(module, "xll_" #fn); check(proc.raw != NULL); \
    if (proc.raw != NULL) { double expected = 0; \
        check(rm_fluidfittings_ ## fn(a, b, c, &expected, NULL) == 0); \
        const XLOPER12 *value = proc.call(a, b, c); check(value->xltype == xltypeNum); \
        check(same_bits(value->val.num, expected)); \
        value = proc.call(-1, b, c); check(value->xltype == xltypeErr && value->val.err == xlerrNum); \
    } } while (0)
static void test_edges(HMODULE module) {
    union { FARPROC raw; XLOPER12 *(*call)(double, double, double); } pressure;
    pressure.raw = GetProcAddress(module, "xll_pressure_drop");
    if (pressure.raw != NULL) {
        const XLOPER12 *value = pressure.call(1e308, 1e308, 1e308);
        check(value->xltype == xltypeErr && value->val.err == xlerrNum);
        value = pressure.call(0, 1000, -3);
        check(value->xltype == xltypeNum && value->val.num == 0);
    }
    union { FARPROC raw; XLOPER12 *(WINAPI *call)(const XLOPER12 *); } info;
    info.raw = GetProcAddress(module, "xlAddInManagerInfo12"); check(info.raw != NULL);
    if (info.raw != NULL) {
        XLOPER12 action = {.val.num = 1, .xltype = xltypeNum};
        check(equal(info.call(&action), L"ricemath fluidfittings"));
        action.xltype = xltypeInt; action.val.w = 1;
        check(equal(info.call(&action), L"ricemath fluidfittings"));
        const XLOPER12 *value = info.call(NULL);
        check(value->xltype == xltypeErr && value->val.err == xlerrValue);
    }
}
/* Given the loaded XLL, when VERSION is called repeatedly, then it returns the C version as text. */
static void test_version(HMODULE module) {
    union { FARPROC raw; XLOPER12 *(*call)(void); } version;
    version.raw = GetProcAddress(module, "xll_version");
    check(version.raw != NULL);
    if (version.raw == NULL) { return; }
    const char *expected = rm_fluidfittings_version();
    wchar_t text[256];
    check(MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, expected, -1, text, 256) > 0);
    check(expected[0] != '\0');
    for (unsigned i = 0; i < 3; ++i) {
        check(equal(version.call(), text));
    }
}
static void test_udfs(HMODULE module) {
    TEST3(change_k_basis, 2, 0.1, 0.2);
    TEST3(pressure_drop, 2, 1000, 3);
    TEST3(k_from_pressure_drop, 9000, 1000, 3);
    union { FARPROC raw; XLOPER12 *(*call)(double, double, double, double); } bend;
    bend.raw = GetProcAddress(module, "xll_bend_rounded"); check(bend.raw != NULL);
    if (bend.raw != NULL) {
        double expected = 0;
        check(rm_fluidfittings_bend_rounded(0.1, 0.2, 90, 0.02, &expected, NULL) == 0);
        const XLOPER12 *value = bend.call(0.1, 0.2, 90, 0.02);
        check(value->xltype == xltypeNum && same_bits(value->val.num, expected));
        value = bend.call(0, 0.2, 90, 0.02); check(value->xltype == xltypeErr && value->val.err == xlerrNum);
    }
}
/* Compile the replay implementation in the gate's harness translation unit. */
#include "replay.h"

#include "docs.h"
#include "uncertain.h"

int main(int argc, char **argv) {
    if (argc < 2) { return 2; }
    wchar_t path[1024];
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 1024) == 0) { return 2; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { fprintf(stderr, "LoadLibraryW failed: %lu\n", GetLastError()); return 1; }
    union { FARPROC raw; int (WINAPI *call)(void); } open, close;
    open.raw = GetProcAddress(module, "xlAutoOpen"); close.raw = GetProcAddress(module, "xlAutoClose");
    check(open.raw != NULL && close.raw != NULL);
    if (open.raw != NULL) { check(open.call() == 1); }
    check(registrations == sizeof rows / sizeof rows[0]); check(frees == 1);
    for (uint64_t i = 0; i < sizeof seen / sizeof seen[0]; ++i) { check(seen[i] == 1); }
    if (argc > 2 && strcmp(argv[2], "--version-only") == 0) {
        test_version(module);
        if (close.raw != NULL) { check(close.call() == 1); }
        check(FreeLibrary(module) != 0);
        printf("XLL version: %u registrations, %u failures\n", registrations, failures);
        return failures == 0 ? 0 : 1;
    }
    test_version(module);
    test_number_form_names();
    test_coverage(module); test_samples(module); test_replay_edges(module);
    replay(module, argc > 2 ? argv[2] : NULL);
    test_udfs(module); test_edges(module); test_docs(module);
    test_uncertain(module, argc > 4 ? argv[4] : NULL);
    reject_registration = 1;
    if (open.raw != NULL) { check(open.call() == 0); check(frees == 2); }
    if (close.raw != NULL) { check(close.call() == 1); }
    check(FreeLibrary(module) != 0);
    printf("XLL: %u registrations, %u failures\n", registrations, failures);
    return failures == 0 ? 0 : 1;
}
