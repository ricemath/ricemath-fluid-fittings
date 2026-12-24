/* Copyright (c) 2026 Kevin J. Rice */
#include "mex.h"
#include "ricemath_fluidfittings.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_fluid_fittings_uncertain.h"
#define MAX_REAL 16
typedef void (*adapter)(mxArray *, const mxArray *const *, size_t, mxArray **);
typedef int32_t (*measured_call)(const double *, const double *, int32_t, double *, double *,
                                 int32_t *, double *, rm_fluidfittings_error_detail *);
typedef struct {
    const char *name; int count; adapter f64; adapter f32;
    measured_call measured; const char *const *real_names; int discrete;
} binding;
static void bad_call(const char *reason) {
    mexErrMsgIdAndTxt("ricemath:fluidfittings:invalid_input", "%s", reason);
}
static double read_value(const mxArray *input, size_t index) {
    if (mxIsSingle(input)) { return (double)((const float *)mxGetData(input))[index]; }
    return ((const double *)mxGetData(input))[index];
}
static int32_t selector(double value) {
    if (!isfinite(value) || value < 0 || value > 5 || floor(value) != value) {
        bad_call("Selector must be an integer code in 0..5");
        return -1;
    }
    return (int32_t)value;
}
static mxArray *error_detail(int32_t status, const rm_fluidfittings_error_detail *detail) {
    const char *fields[] = {"status", "kind_name", "field", "reason"};
    mxArray *fault = mxCreateStructMatrix(1, 1, 4, fields);
    mxSetField(fault, 0, "status", mxCreateDoubleScalar(status));
    mxSetField(fault, 0, "kind_name", mxCreateString(rm_fluidfittings_error_kind_name(status)));
    mxSetField(fault, 0, "field", mxCreateString(detail->field));
    mxSetField(fault, 0, "reason", mxCreateString(detail->reason));
    const char *optional[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t integers[] = {detail->expected, detail->found, detail->index};
    const double values[] = {detail->expected_value, detail->found_value};
    for (unsigned int index = 0; index < 5; ++index) {
        if ((detail->set & (1u << index)) != 0) {
            mxArray *value = index < 3 ? mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL)
                                       : mxCreateDoubleScalar(values[index - 3]);
            if (index < 3) { *(uint64_t *)mxGetData(value) = integers[index]; }
            (void)mxAddField(fault, optional[index]);
            mxSetField(fault, 0, optional[index], value);
        }
    }
    return fault;
}
#include "ricemath_fluidfittings_mex_table.h"
static const binding *find_binding(const char *name) {
    for (size_t index = 0; index < sizeof(bindings) / sizeof(bindings[0]); ++index) {
        if (strcmp(name, bindings[index].name) == 0) { return &bindings[index]; }
    }
    bad_call("Unknown function name");
    return NULL;
}
static mxArray *function_names(void) {
    const size_t count = sizeof(bindings) / sizeof(bindings[0]);
    mxArray *result = mxCreateCellMatrix((mwSize)(count + 2), 1);
    for (size_t index = 0; index < count; ++index) {
        mxSetCell(result, (mwIndex)index, mxCreateString(bindings[index].name));
    }
    mxSetCell(result, (mwIndex)count, mxCreateString("version"));
    mxSetCell(result, (mwIndex)(count + 1), mxCreateString("functions"));
    return result;
}
static double measured_scalar(const mxArray *item) {
    if ((!mxIsDouble(item) && !mxIsSingle(item)) || mxIsComplex(item) || mxIsSparse(item) ||
        mxGetNumberOfElements(item) != 1) {
        bad_call("Measured calls take real floating scalars and scalar structs");
        return 0.0;
    }
    return read_value(item, 0);
}
static int has_struct(int nrhs, const mxArray *prhs[]) {
    for (int arg = 1; arg < nrhs; ++arg) {
        if (mxIsStruct(prhs[arg])) { return 1; }
    }
    return 0;
}
static mxArray *measured_result(const binding *entry, const char *name, int real,
                                const double *grad, double out, double spread, int32_t note) {
    const int32_t kind = note & 255;
    const int32_t place = (note >> 8) - 1;
    const char *input = place >= 0 && place < real ? entry->real_names[place] : "seam";
    if (kind == 2) {
        char message[200];
        (void)snprintf(message, sizeof(message), "%s: unavailable output near input %s", name, input);
        mexErrMsgIdAndTxt("ricemath:fluidfittings:unavailable", "%s", message);
    }
    const char *fields[] = {"value", "std_dev", "gradient", "near_limit"};
    mxArray *result = mxCreateStructMatrix(1, 1, 4, fields);
    mxArray *gradient = mxCreateDoubleMatrix(1, (mwSize)real, mxREAL);
    (void)memcpy(mxGetData(gradient), grad, (size_t)real * sizeof(double));
    mxSetField(result, 0, "value", mxCreateDoubleScalar(out));
    mxSetField(result, 0, "std_dev", mxCreateDoubleScalar(spread));
    mxSetField(result, 0, "gradient", gradient);
    mxSetField(result, 0, "near_limit", mxCreateString(kind == 1 ? input : ""));
    return result;
}
/* Measured path: reached only after the numeric check found a nonnumber. */
static mxArray *evaluate_measured(const binding *entry, int nrhs, const mxArray *prhs[],
                                  mxArray **fault) {
    if (entry->measured == NULL) { bad_call("This function does not accept measured inputs"); return NULL; }
    double value[MAX_REAL] = {0};
    double spread[MAX_REAL] = {0};
    int32_t code = 0;
    int real = 0;
    for (int arg = 0; arg < entry->count; ++arg) {
        const mxArray *item = prhs[arg + 1];
        if (arg == entry->discrete) {
            if (mxIsStruct(item)) { bad_call("Selector must be a plain number"); return NULL; }
            code = selector(measured_scalar(item));
            continue;
        }
        if (mxIsStruct(item)) {
            const mxArray *center = mxGetField(item, 0, "value");
            const mxArray *deviation = mxGetField(item, 0, "std_dev");
            if (mxGetNumberOfElements(item) != 1) {
                bad_call("Struct arrays are not accepted; pass one scalar struct per input");
                return NULL;
            }
            if (center == NULL || deviation == NULL || mxGetNumberOfFields(item) != 2) {
                bad_call("A measured struct needs exactly the fields value and std_dev");
                return NULL;
            }
            value[real] = measured_scalar(center);
            spread[real] = measured_scalar(deviation);
        } else {
            value[real] = measured_scalar(item);
        }
        ++real;
    }
    double out = 0;
    double out_spread = 0;
    double grad[MAX_REAL] = {0};
    int32_t note = 0;
    rm_fluidfittings_error_detail detail;
    const int32_t status = entry->measured(value, spread, code, &out, &out_spread, &note, grad, &detail);
    if (status != 0) {
        *fault = error_detail(status, &detail);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return measured_result(entry, entry->name, real, grad, out, out_spread, note);
}
static mxArray *evaluate(const binding *entry, int nrhs, const mxArray *prhs[], mxArray **fault) {
    if (nrhs - 1 != entry->count) { bad_call("Wrong number of inputs"); return NULL; }
    const mwSize scalar_shape[2] = {1, 1};
    const mwSize *shape = entry->count == 0 ? scalar_shape : mxGetDimensions(prhs[1]);
    const mwSize dimensions = entry->count == 0 ? 2 : mxGetNumberOfDimensions(prhs[1]);
    const mxClassID precision = entry->count == 0 ? mxDOUBLE_CLASS : mxGetClassID(prhs[1]);
    for (int arg = 1; arg < nrhs; ++arg) {
        if ((precision != mxDOUBLE_CLASS && precision != mxSINGLE_CLASS) ||
            mxGetClassID(prhs[arg]) != precision || mxIsComplex(prhs[arg]) ||
            mxIsSparse(prhs[arg]) || mxGetNumberOfDimensions(prhs[arg]) != dimensions ||
            memcmp(shape, mxGetDimensions(prhs[arg]), (size_t)dimensions * sizeof(*shape)) != 0) {
            if (has_struct(nrhs, prhs)) { return evaluate_measured(entry, nrhs, prhs, fault); }
            bad_call("Gateway inputs must have equal shape and floating precision"); return NULL;
        }
    }
    mxArray *result = mxCreateNumericArray(dimensions, shape, precision, mxREAL);
    const adapter invoke = precision == mxSINGLE_CLASS ? entry->f32 : entry->f64;
    for (size_t index = 0; index < mxGetNumberOfElements(result); ++index) {
        invoke(result, prhs + 1, index, fault);
        if (*fault != NULL) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
    }
    return result;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[100];
    if (nrhs < 1 || nlhs > 2 || !mxIsChar(prhs[0]) || mxGetM(prhs[0]) != 1 ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        bad_call("Expected a function name and at most two outputs"); return;
    }
    mxArray *result = NULL;
    mxArray *fault = NULL;
    if (strcmp(name, "version") == 0 || strcmp(name, "functions") == 0) {
        if (nrhs != 1) { bad_call("Command takes no inputs"); return; }
        result = strcmp(name, "version") == 0 ? mxCreateString(rm_fluidfittings_version())
                                               : function_names();
    } else {
        const binding *entry = find_binding(name);
        if (entry == NULL) { return; }
        result = evaluate(entry, nrhs, prhs, &fault);
    }
    if (nlhs == 2) { plhs[1] = fault == NULL ? mxCreateDoubleMatrix(0, 0, mxREAL) : fault; }
    else if (fault != NULL) {
        char identifier[100];
        char kind[40];
        (void)mxGetString(mxGetField(fault, 0, "kind_name"), kind, sizeof(kind));
        (void)snprintf(identifier, sizeof(identifier), "ricemath:fluidfittings:%s", kind);
        mxDestroyArray(fault);
        mxDestroyArray(result);
        mexErrMsgIdAndTxt(identifier, "%s", "C call failed; request two outputs for details");
        return;
    }
    if (nlhs == 0) { mxDestroyArray(result); } else { plhs[0] = result; }
}
