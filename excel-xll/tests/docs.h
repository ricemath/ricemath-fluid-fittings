/* Included by harness.c so the gate runs the document check with the UDF tests. */
static const char *const doc_ids[] = {
    "| `FLUIDFITTINGS.VERSION` |",
#define UDF(fn, id, shape, help) "| `FLUIDFITTINGS." #id "` |",
#include "udf_list.h"
#undef UDF
#define UDFU(fn, id, shape, help) "| `FLUIDFITTINGS." #id "_U` |",
#include "udf_list_u.h"
#undef UDFU
};
static const struct {
    const char *function, *formula;
    double args[3];
    unsigned arity;
    int error;
} doc_examples[] = {
    {"cv_to_k", "FLUIDFITTINGS.CV_TO_K(10, 0.1)", {10, 0.1}, 2, 0},
    {"expansion_sudden", "FLUIDFITTINGS.EXPANSION_SUDDEN(0.05, 0.1)", {0.05, 0.1}, 2, 0},
    {"pressure_drop", "FLUIDFITTINGS.PRESSURE_DROP(2, 1000, 3)", {2, 1000, 3}, 3, 0},
    {"pressure_drop", "FLUIDFITTINGS.PRESSURE_DROP(-1, 1000, 3)", {-1, 1000, 3}, 3, 1}
};
static int doc_line(FILE *file, char *line, int capacity) {
    if (fgets(line, capacity, file) == NULL) { return 0; }
    line[strcspn(line, "\r\n")] = '\0';
    return 1;
}
static int doc_example_lines(HMODULE module, char output[4][256]) {
    for (size_t i = 0; i < sizeof doc_examples / sizeof doc_examples[0]; ++i) {
        char symbol[128];
        (void)snprintf(symbol, sizeof symbol, "xll_%s", doc_examples[i].function);
        FARPROC proc = GetProcAddress(module, symbol);
        if (proc == NULL) { fprintf(stderr, "Document example: missing %s\n", symbol); return 0; }
        const XLOPER12 *value = invoke(proc, doc_examples[i].arity, doc_examples[i].args);
        if (value == NULL) { return 0; }
        if (doc_examples[i].error != 0) {
            if (value->xltype != xltypeErr || value->val.err != xlerrNum) { return 0; }
            (void)snprintf(output[i], 256, "%s = #NUM!", doc_examples[i].formula);
        } else {
            if (value->xltype != xltypeNum) { return 0; }
            (void)snprintf(output[i], 256, "%s = %.12g", doc_examples[i].formula, value->val.num);
        }
        puts(output[i]);
    }
    return 1;
}
static int doc_compare_example(FILE *file, const char *const output[4]) {
    char line[1024] = "";
    if (doc_line(file, line, sizeof line) == 0 || strcmp(line, "```text") != 0) {
        fprintf(stderr, "Document example: expected ```text, found: %s\n", line); return 0;
    }
    for (unsigned i = 0; i < 4; ++i) {
        if (doc_line(file, line, sizeof line) == 0 || strcmp(line, output[i]) != 0) {
            fprintf(stderr, "Document example line %u: expected: %s\nfound: %s\n", i + 1, output[i], line);
            return 0;
        }
    }
    if (doc_line(file, line, sizeof line) == 0 || strcmp(line, "```") != 0) {
        fprintf(stderr, "Document example: expected closing ```, found: %s\n", line); return 0;
    }
    return 1;
}
static void test_docs(HMODULE module) {
    char output[4][256];
    if (doc_example_lines(module, output) == 0) {
        fprintf(stderr, "Document example: unexpected UDF result\n"); check(0); return;
    }
    const char *expected[] = {output[0], output[1], output[2], output[3]};
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { fprintf(stderr, "Cannot open docs/excel-xll.md\n"); check(0); return; }
    unsigned listed[sizeof doc_ids / sizeof doc_ids[0]] = {0};
    char line[1024];
    unsigned examples = 0;
    while (doc_line(file, line, sizeof line) != 0) {
        for (size_t i = 0; i < sizeof doc_ids / sizeof doc_ids[0]; ++i) {
            if (strncmp(line, doc_ids[i], strlen(doc_ids[i])) == 0) { ++listed[i]; }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++examples; check(doc_compare_example(file, expected));
        }
    }
    check(ferror(file) == 0); check(fclose(file) == 0);
    if (examples != 1) { fprintf(stderr, "Document: expected one example marker\n"); check(0); }
    for (size_t i = 0; i < sizeof doc_ids / sizeof doc_ids[0]; ++i) {
        if (listed[i] != 1) { fprintf(stderr, "Document: expected one function row for %s\n", doc_ids[i]); check(0); }
    }
}
