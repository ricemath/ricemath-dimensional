#include <mex.h>
#include <string.h>
#include <stdio.h>
#include "ricemath_dimensional.h"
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
static void check_status(int32_t status, const rm_dimensional_error_detail *detail) {
    if (status != 0) {
        char identifier[96];
        (void)snprintf(identifier, sizeof(identifier), "ricemath:dimensional:%s",
                       rm_dimensional_error_kind_name(status));
        mexErrMsgIdAndTxt(identifier, "%s: %s", detail->field, detail->reason);
    }
}
#include "ricemath_dimensional_mex_table.h"
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[96];
    if (nrhs < 1 || nlhs > 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:dimensional:invalid_input", "Expected a function name");
    }
    mxArray *out = NULL;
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
        out = dispatch(name, nrhs - 1, prhs + 1);
    }
    if (nlhs == 0) { mxDestroyArray(out); } else { plhs[0] = out; }
}
