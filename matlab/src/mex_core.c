#include <mex.h>
#include <string.h>
#include <stdbool.h>
#include "ricemath_dimensional.h"
#include "ricemath_dimensional_uncertain.h"
static void require_count(int actual, int expected) {
    if (actual != expected) {
        mexErrMsgIdAndTxt("ricemath:dimensional:invalid_input", "Wrong argument count");
    }
}
static void require_value(const mxArray *value, mxClassID kind, size_t count) {
    if (value == NULL || mxGetClassID(value) != kind || mxIsComplex(value) ||
        mxIsSparse(value) || (count != 0 && mxGetNumberOfElements(value) != count)) {
        mexErrMsgIdAndTxt("ricemath:dimensional:invalid_input", "Wrong input type or shape");
    }
}
static void require_struct(const mxArray *value) {
    if (value == NULL || !mxIsStruct(value) || mxGetNumberOfElements(value) != 1) {
        mexErrMsgIdAndTxt("ricemath:dimensional:invalid_input", "Expected a scalar struct");
    }
}
static size_t vector_length(const mxArray *value) {
    const size_t count = mxGetNumberOfElements(value);
    if (mxGetNumberOfDimensions(value) != 2 ||
        (count != 0 && mxGetM(value) != 1 && mxGetN(value) != 1)) {
        mexErrMsgIdAndTxt("ricemath:dimensional:invalid_input", "Expected a real vector");
    }
    return count;
}
static size_t read_size(const mxArray *value, mwIndex index) {
    uint64_t number;
    memcpy(&number, (const char *)mxGetData(value) + (size_t)index * sizeof(number), sizeof(number));
    if (number > SIZE_MAX) {
        mexErrMsgIdAndTxt("ricemath:dimensional:invalid_input", "Index exceeds size_t");
    }
    return (size_t)number;
}
static size_t array_count(size_t count, const mxArray *value) {
    const size_t next = mxGetNumberOfElements(value);
    if (count != 1 && next != 1 && next != count) {
        mexErrMsgIdAndTxt("ricemath:dimensional:invalid_input", "Incompatible input shapes");
    }
    return count == 1 ? next : count;
}
static void read_element(void *out, const mxArray *value, size_t index, size_t width) {
    const size_t offset = mxGetNumberOfElements(value) == 1 ? 0 : index;
    memcpy(out, (const char *)mxGetData(value) + offset * width, width);
}
static mxArray *array_output(int nrhs, const mxArray *args[], mxClassID kind) {
    for (int i = 0; i < nrhs; ++i) {
        if (mxGetNumberOfElements(args[i]) != 1) {
            return mxCreateNumericArray(mxGetNumberOfDimensions(args[i]),
                                        mxGetDimensions(args[i]), kind, mxREAL);
        }
    }
    return mxCreateNumericMatrix(1, 1, kind, mxREAL);
}
static bool check_status(int32_t status, const rm_dimensional_error_detail *detail,
                         mxArray **fault) {
    if (status == 0) { return false; }
    const char *fields[] = {"status", "kind_name", "field", "reason"};
    *fault = mxCreateStructMatrix(1, 1, 4, fields);
    mxSetField(*fault, 0, "status", mxCreateDoubleScalar((double)status));
    mxSetField(*fault, 0, "kind_name", mxCreateString(rm_dimensional_error_kind_name(status)));
    mxSetField(*fault, 0, "field", mxCreateString(detail->field));
    mxSetField(*fault, 0, "reason", mxCreateString(detail->reason));
    const char *optional[] = {"expected", "found", "index", "expected_value", "found_value"};
    for (unsigned int i = 0; i < 5; ++i) {
        if ((detail->set & (1U << i)) != 0) {
            mxArray *value;
            if (i < 3) {
                const uint64_t integers[] = {detail->expected, detail->found, detail->index};
                value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
                memcpy(mxGetData(value), &integers[i], sizeof(uint64_t));
            } else {
                value = mxCreateDoubleScalar(i == 3 ? detail->expected_value : detail->found_value);
            }
            (void)mxAddField(*fault, optional[i]);
            mxSetField(*fault, 0, optional[i], value);
        }
    }
    return true;
}
static double read_real(const mxArray *value) {
    if (value == NULL || !(mxIsDouble(value) || mxIsSingle(value)) || mxIsComplex(value) ||
        mxIsSparse(value) || mxGetNumberOfElements(value) != 1) {
        mexErrMsgIdAndTxt("ricemath:dimensional:invalid_input",
                          "Expected a real scalar or a struct with value and std_dev");
    }
    return mxGetScalar(value);
}
static void read_measured(const mxArray *arg, double *value, double *deviation) {
    if (mxIsStruct(arg)) {
        require_struct(arg);
        *value = read_real(mxGetField(arg, 0, "value"));
        *deviation = read_real(mxGetField(arg, 0, "std_dev"));
    } else {
        *value = read_real(arg);
        *deviation = 0.0;
    }
}
static mxArray *pack_measured(double result, double spread, int32_t note, const double *grad,
                              int count) {
    const char *fields[] = {"value", "std_dev", "gradient", "unavailable"};
    const int32_t kind = RM_DIMENSIONAL_NOTE_KIND(note);
    const int32_t input = RM_DIMENSIONAL_NOTE_INPUT(note);
    mxArray *out = mxCreateStructMatrix(1, 1, 4, fields);
    mxArray *gradient = mxCreateDoubleMatrix(1, (mwSize)count, mxREAL);
    memcpy(mxGetPr(gradient), grad, (size_t)count * sizeof(double));
    mxSetField(out, 0, "value", mxCreateDoubleScalar(result));
    mxSetField(out, 0, "gradient", gradient);
    if (kind == RM_DIMENSIONAL_NOTE_UNAVAILABLE) {
        mxSetField(out, 0, "std_dev", mxCreateDoubleScalar(mxGetNaN()));
        mxSetField(out, 0, "unavailable",
                   mxCreateString("no linear uncertainty: the slope is not available"));
    } else {
        mxSetField(out, 0, "std_dev", mxCreateDoubleScalar(spread));
        mxSetField(out, 0, "unavailable", mxCreateString(""));
    }
    if (kind == RM_DIMENSIONAL_NOTE_NEAR_LIMIT) {
        mexWarnMsgIdAndTxt("ricemath:dimensional:near_limit", "near_limit: input %d",
                           (int)input + 1);
    }
    return out;
}
#include "ricemath_dimensional_mex_table.h"
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[96];
    if (nrhs < 1 || nlhs > 2 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:dimensional:invalid_input", "Expected a function name");
    }
    mxArray *out = NULL;
    mxArray *fault = NULL;
    if (strcmp(name, "version") == 0) {
        require_count(nrhs, 1);
        out = mxCreateString(rm_dimensional_version());
    } else if (strcmp(name, "functions") == 0) {
        require_count(nrhs, 1);
        const mwSize count = (mwSize)(sizeof(function_names) / sizeof(function_names[0]));
        out = mxCreateCellMatrix(1, count);
        for (mwIndex i = 0; i < count; ++i) {
            mxSetCell(out, i, mxCreateString(function_names[i]));
        }
    } else {
        out = dispatch(name, nrhs - 1, prhs + 1, &fault);
    }
    if (nlhs == 2) {
        plhs[1] = fault == NULL ? mxCreateDoubleMatrix(0, 0, mxREAL) : fault;
    } else if (fault != NULL) {
        mxDestroyArray(fault);
    }
    if (nlhs == 0) { mxDestroyArray(out); } else { plhs[0] = out; }
}
