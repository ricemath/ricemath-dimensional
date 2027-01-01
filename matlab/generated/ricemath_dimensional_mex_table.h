static mxArray *pack_rm_dimensional_dimension(const rm_dimensional_dimension *value) {
const char *names[] = {"exponents"};
mxArray *out = mxCreateStructMatrix(1, 1, 1, names);
mxArray *exponents = mxCreateNumericMatrix(1, RM_DIMENSIONAL_BASE_COUNT, mxINT32_CLASS, mxREAL);
memcpy(mxGetData(exponents), &value->exponents, sizeof(value->exponents));
mxSetField(out, 0, "exponents", exponents);
return out; }
static rm_dimensional_dimension unpack_at_rm_dimensional_dimension(const mxArray *value, mwIndex i) {
rm_dimensional_dimension out;
const mxArray *exponents = mxGetField(value, i, "exponents");
require_value(exponents, mxINT32_CLASS, RM_DIMENSIONAL_BASE_COUNT);
memcpy(&out.exponents, mxGetData(exponents), sizeof(out.exponents));
return out; }
static rm_dimensional_dimension unpack_rm_dimensional_dimension(const mxArray *value) {
require_struct(value);
return unpack_at_rm_dimensional_dimension(value, 0); }
static mxArray *pack_rm_dimensional_rational(const rm_dimensional_rational *value) {
const char *names[] = {"num","den"};
mxArray *out = mxCreateStructMatrix(1, 1, 2, names);
mxArray *num = mxCreateNumericMatrix(1, 1, mxINT64_CLASS, mxREAL);
memcpy(mxGetData(num), &value->num, sizeof(value->num));
mxSetField(out, 0, "num", num);
mxArray *den = mxCreateNumericMatrix(1, 1, mxINT64_CLASS, mxREAL);
memcpy(mxGetData(den), &value->den, sizeof(value->den));
mxSetField(out, 0, "den", den);
return out; }
static rm_dimensional_rational unpack_at_rm_dimensional_rational(const mxArray *value, mwIndex i) {
rm_dimensional_rational out;
const mxArray *num = mxGetField(value, i, "num");
require_value(num, mxINT64_CLASS, 1);
memcpy(&out.num, mxGetData(num), sizeof(out.num));
const mxArray *den = mxGetField(value, i, "den");
require_value(den, mxINT64_CLASS, 1);
memcpy(&out.den, mxGetData(den), sizeof(out.den));
return out; }
static rm_dimensional_rational unpack_rm_dimensional_rational(const mxArray *value) {
require_struct(value);
return unpack_at_rm_dimensional_rational(value, 0); }
static mxArray *pack_rm_dimensional_factor(const rm_dimensional_factor *value) {
const char *names[] = {"dimension","exponent","name"};
mxArray *out = mxCreateStructMatrix(1, 1, 3, names);
mxSetField(out, 0, "dimension", pack_rm_dimensional_dimension(&value->dimension));
mxArray *exponent = mxCreateNumericMatrix(1, 1, mxINT32_CLASS, mxREAL);
memcpy(mxGetData(exponent), &value->exponent, sizeof(value->exponent));
mxSetField(out, 0, "exponent", exponent);
mxSetField(out, 0, "name", mxCreateString(value->name));
return out; }
static mxArray *pack_rm_dimensional_number(const rm_dimensional_number *value) {
const char *names[] = {"symbol","name","function","definition","denominator","factor_count","factors"};
mxArray *out = mxCreateStructMatrix(1, 1, 7, names);
mxSetField(out, 0, "symbol", mxCreateString(value->symbol));
mxSetField(out, 0, "name", mxCreateString(value->name));
mxSetField(out, 0, "function", mxCreateString(value->function));
mxSetField(out, 0, "definition", mxCreateString(value->definition));
mxArray *denominator = mxCreateNumericMatrix(1, 1, mxINT32_CLASS, mxREAL);
memcpy(mxGetData(denominator), &value->denominator, sizeof(value->denominator));
mxSetField(out, 0, "denominator", denominator);
mxArray *factor_count = mxCreateNumericMatrix(1, 1, mxINT32_CLASS, mxREAL);
memcpy(mxGetData(factor_count), &value->factor_count, sizeof(value->factor_count));
mxSetField(out, 0, "factor_count", factor_count);
mxArray *factors = mxCreateCellMatrix(1, RM_DIMENSIONAL_MAX_FACTORS);
for (mwIndex i = 0; i < RM_DIMENSIONAL_MAX_FACTORS; ++i) {
mxSetCell(factors, i, pack_rm_dimensional_factor(&value->factors[i])); }
mxSetField(out, 0, "factors", factors);
return out; }
static mxArray *pack_rationals(const rm_dimensional_rational *rows, size_t n) {
const char *fields[] = {"num", "den"};
mxArray *out = mxCreateStructMatrix((mwSize)n, 1, 2, fields);
for (mwIndex i = 0; i < (mwIndex)n; ++i) {
mxArray *item = pack_rm_dimensional_rational(&rows[i]);
for (int j = 0; j < 2; ++j) {
mxSetField(out, i, fields[j], mxDuplicateArray(mxGetField(item, 0, fields[j]))); }
mxDestroyArray(item); } return out; }
static mxArray *pack_rm_dimensional_echelon(const rm_dimensional_echelon *e) {
const char *fields[] = {"entries", "pivots", "rank", "variables"};
mxArray *out = mxCreateStructMatrix(1, 1, 4, fields);
mxArray *entries = mxCreateCellMatrix(RM_DIMENSIONAL_BASE_COUNT, 1);
for (mwIndex i = 0; i < RM_DIMENSIONAL_BASE_COUNT; ++i) {
mxSetCell(entries, i, pack_rationals(e->entries[i], RM_DIMENSIONAL_MAX_VARIABLES)); }
mxSetField(out, 0, "entries", entries);
mxArray *pivots = mxCreateNumericMatrix(RM_DIMENSIONAL_BASE_COUNT, 1,
mxINT32_CLASS, mxREAL);
memcpy(mxGetData(pivots), e->pivots, sizeof(e->pivots));
mxSetField(out, 0, "pivots", pivots);
for (int i = 2; i < 4; ++i) {
mxArray *value = mxCreateNumericMatrix(1, 1, mxINT32_CLASS, mxREAL);
const int32_t number = i == 2 ? e->rank : e->variables;
memcpy(mxGetData(value), &number, sizeof(number));
mxSetField(out, 0, fields[i], value); } return out; }
static mxArray *call_reynolds_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
double value[4]; double deviation[4]; double grad[4];
for (int i = 0; i < 4; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_reynolds_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 4); }
static mxArray *call_reynolds_kinematic_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_reynolds_kinematic_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_mach_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
double value[2]; double deviation[2]; double grad[2];
for (int i = 0; i < 2; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_mach_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 2); }
static mxArray *call_froude_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_froude_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_euler_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_euler_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_strouhal_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_strouhal_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_knudsen_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
double value[2]; double deviation[2]; double grad[2];
for (int i = 0; i < 2; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_knudsen_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 2); }
static mxArray *call_weber_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
double value[4]; double deviation[4]; double grad[4];
for (int i = 0; i < 4; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_weber_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 4); }
static mxArray *call_capillary_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_capillary_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_bond_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
double value[4]; double deviation[4]; double grad[4];
for (int i = 0; i < 4; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_bond_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 4); }
static mxArray *call_prandtl_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_prandtl_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_nusselt_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_nusselt_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_biot_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_biot_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_peclet_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_peclet_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_stanton_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
double value[4]; double deviation[4]; double grad[4];
for (int i = 0; i < 4; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_stanton_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 4); }
static mxArray *call_fourier_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_fourier_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_schmidt_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
double value[2]; double deviation[2]; double grad[2];
for (int i = 0; i < 2; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_schmidt_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 2); }
static mxArray *call_sherwood_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_sherwood_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_lewis_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
double value[2]; double deviation[2]; double grad[2];
for (int i = 0; i < 2; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_lewis_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 2); }
static mxArray *call_mass_peclet_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_mass_peclet_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_grashof_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 5);
double value[5]; double deviation[5]; double grad[5];
for (int i = 0; i < 5; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_grashof_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 5); }
static mxArray *call_rayleigh_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 6);
double value[6]; double deviation[6]; double grad[6];
for (int i = 0; i < 6; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_rayleigh_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 6); }
static mxArray *call_richardson_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 5);
double value[5]; double deviation[5]; double grad[5];
for (int i = 0; i < 5; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_richardson_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 5); }
static mxArray *call_eckert_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_eckert_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_archimedes_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 5);
double value[5]; double deviation[5]; double grad[5];
for (int i = 0; i < 5; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_archimedes_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 5); }
static mxArray *call_galilei_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_galilei_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_morton_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 5);
double value[5]; double deviation[5]; double grad[5];
for (int i = 0; i < 5; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_morton_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 5); }
static mxArray *call_ohnesorge_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
double value[4]; double deviation[4]; double grad[4];
for (int i = 0; i < 4; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_ohnesorge_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 4); }
static mxArray *call_dean_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 5);
double value[5]; double deviation[5]; double grad[5];
for (int i = 0; i < 5; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_dean_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 5); }
static mxArray *call_rossby_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_rossby_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_ekman_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_ekman_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_cauchy_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_cauchy_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_stokes_number_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_stokes_number_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_hartmann_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
double value[4]; double deviation[4]; double grad[4];
for (int i = 0; i < 4; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_hartmann_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 4); }
static mxArray *call_jakob_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_jakob_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_stefan_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_stefan_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_graetz_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
double value[4]; double deviation[4]; double grad[4];
for (int i = 0; i < 4; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_graetz_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 4); }
static mxArray *call_boiling_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_boiling_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_damkohler_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_damkohler_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_thiele_modulus_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_thiele_modulus_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_mass_stanton_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
double value[2]; double deviation[2]; double grad[2];
for (int i = 0; i < 2; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_mass_stanton_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 2); }
static mxArray *call_mass_biot_u(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
double value[3]; double deviation[3]; double grad[3];
for (int i = 0; i < 3; ++i) { read_measured(args[i], &value[i], &deviation[i]); }
double result; double spread; int32_t note;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_mass_biot_propagate(value, deviation, NULL, &result, &spread, &note, grad, &detail);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
return pack_measured(result, spread, note, grad, 3); }
static mxArray *call_reynolds(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxDOUBLE_CLASS, 0);
count = array_count(count, args[3]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double rho;
read_element(&rho, args[0], i, sizeof(rho));
double v;
read_element(&v, args[1], i, sizeof(v));
double l;
read_element(&l, args[2], i, sizeof(l));
double mu;
read_element(&mu, args[3], i, sizeof(mu));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_reynolds(rho, v, l, mu, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_reynolds_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxSINGLE_CLASS, 0);
count = array_count(count, args[3]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float rho;
read_element(&rho, args[0], i, sizeof(rho));
float v;
read_element(&v, args[1], i, sizeof(v));
float l;
read_element(&l, args[2], i, sizeof(l));
float mu;
read_element(&mu, args[3], i, sizeof(mu));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_reynolds_f32(rho, v, l, mu, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_reynolds_kinematic(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double v;
read_element(&v, args[0], i, sizeof(v));
double l;
read_element(&l, args[1], i, sizeof(l));
double nu;
read_element(&nu, args[2], i, sizeof(nu));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_reynolds_kinematic(v, l, nu, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_reynolds_kinematic_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float v;
read_element(&v, args[0], i, sizeof(v));
float l;
read_element(&l, args[1], i, sizeof(l));
float nu;
read_element(&nu, args[2], i, sizeof(nu));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_reynolds_kinematic_f32(v, l, nu, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_mach(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double v;
read_element(&v, args[0], i, sizeof(v));
double c;
read_element(&c, args[1], i, sizeof(c));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_mach(v, c, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_mach_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float v;
read_element(&v, args[0], i, sizeof(v));
float c;
read_element(&c, args[1], i, sizeof(c));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_mach_f32(v, c, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_froude(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double v;
read_element(&v, args[0], i, sizeof(v));
double g;
read_element(&g, args[1], i, sizeof(g));
double l;
read_element(&l, args[2], i, sizeof(l));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_froude(v, g, l, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_froude_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float v;
read_element(&v, args[0], i, sizeof(v));
float g;
read_element(&g, args[1], i, sizeof(g));
float l;
read_element(&l, args[2], i, sizeof(l));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_froude_f32(v, g, l, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_euler(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double dp;
read_element(&dp, args[0], i, sizeof(dp));
double rho;
read_element(&rho, args[1], i, sizeof(rho));
double v;
read_element(&v, args[2], i, sizeof(v));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_euler(dp, rho, v, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_euler_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float dp;
read_element(&dp, args[0], i, sizeof(dp));
float rho;
read_element(&rho, args[1], i, sizeof(rho));
float v;
read_element(&v, args[2], i, sizeof(v));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_euler_f32(dp, rho, v, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_strouhal(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double f;
read_element(&f, args[0], i, sizeof(f));
double l;
read_element(&l, args[1], i, sizeof(l));
double v;
read_element(&v, args[2], i, sizeof(v));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_strouhal(f, l, v, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_strouhal_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float f;
read_element(&f, args[0], i, sizeof(f));
float l;
read_element(&l, args[1], i, sizeof(l));
float v;
read_element(&v, args[2], i, sizeof(v));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_strouhal_f32(f, l, v, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_knudsen(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double lambda;
read_element(&lambda, args[0], i, sizeof(lambda));
double l;
read_element(&l, args[1], i, sizeof(l));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_knudsen(lambda, l, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_knudsen_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float lambda;
read_element(&lambda, args[0], i, sizeof(lambda));
float l;
read_element(&l, args[1], i, sizeof(l));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_knudsen_f32(lambda, l, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_weber(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxDOUBLE_CLASS, 0);
count = array_count(count, args[3]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double rho;
read_element(&rho, args[0], i, sizeof(rho));
double v;
read_element(&v, args[1], i, sizeof(v));
double l;
read_element(&l, args[2], i, sizeof(l));
double sigma;
read_element(&sigma, args[3], i, sizeof(sigma));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_weber(rho, v, l, sigma, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_weber_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxSINGLE_CLASS, 0);
count = array_count(count, args[3]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float rho;
read_element(&rho, args[0], i, sizeof(rho));
float v;
read_element(&v, args[1], i, sizeof(v));
float l;
read_element(&l, args[2], i, sizeof(l));
float sigma;
read_element(&sigma, args[3], i, sizeof(sigma));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_weber_f32(rho, v, l, sigma, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_capillary(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double mu;
read_element(&mu, args[0], i, sizeof(mu));
double v;
read_element(&v, args[1], i, sizeof(v));
double sigma;
read_element(&sigma, args[2], i, sizeof(sigma));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_capillary(mu, v, sigma, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_capillary_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float mu;
read_element(&mu, args[0], i, sizeof(mu));
float v;
read_element(&v, args[1], i, sizeof(v));
float sigma;
read_element(&sigma, args[2], i, sizeof(sigma));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_capillary_f32(mu, v, sigma, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_bond(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxDOUBLE_CLASS, 0);
count = array_count(count, args[3]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double drho;
read_element(&drho, args[0], i, sizeof(drho));
double g;
read_element(&g, args[1], i, sizeof(g));
double l;
read_element(&l, args[2], i, sizeof(l));
double sigma;
read_element(&sigma, args[3], i, sizeof(sigma));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_bond(drho, g, l, sigma, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_bond_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxSINGLE_CLASS, 0);
count = array_count(count, args[3]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float drho;
read_element(&drho, args[0], i, sizeof(drho));
float g;
read_element(&g, args[1], i, sizeof(g));
float l;
read_element(&l, args[2], i, sizeof(l));
float sigma;
read_element(&sigma, args[3], i, sizeof(sigma));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_bond_f32(drho, g, l, sigma, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_prandtl(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double cp;
read_element(&cp, args[0], i, sizeof(cp));
double mu;
read_element(&mu, args[1], i, sizeof(mu));
double k;
read_element(&k, args[2], i, sizeof(k));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_prandtl(cp, mu, k, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_prandtl_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float cp;
read_element(&cp, args[0], i, sizeof(cp));
float mu;
read_element(&mu, args[1], i, sizeof(mu));
float k;
read_element(&k, args[2], i, sizeof(k));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_prandtl_f32(cp, mu, k, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_nusselt(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double h;
read_element(&h, args[0], i, sizeof(h));
double l;
read_element(&l, args[1], i, sizeof(l));
double k;
read_element(&k, args[2], i, sizeof(k));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_nusselt(h, l, k, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_nusselt_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float h;
read_element(&h, args[0], i, sizeof(h));
float l;
read_element(&l, args[1], i, sizeof(l));
float k;
read_element(&k, args[2], i, sizeof(k));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_nusselt_f32(h, l, k, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_biot(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double h;
read_element(&h, args[0], i, sizeof(h));
double l;
read_element(&l, args[1], i, sizeof(l));
double k;
read_element(&k, args[2], i, sizeof(k));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_biot(h, l, k, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_biot_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float h;
read_element(&h, args[0], i, sizeof(h));
float l;
read_element(&l, args[1], i, sizeof(l));
float k;
read_element(&k, args[2], i, sizeof(k));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_biot_f32(h, l, k, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_peclet(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double v;
read_element(&v, args[0], i, sizeof(v));
double l;
read_element(&l, args[1], i, sizeof(l));
double alpha;
read_element(&alpha, args[2], i, sizeof(alpha));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_peclet(v, l, alpha, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_peclet_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float v;
read_element(&v, args[0], i, sizeof(v));
float l;
read_element(&l, args[1], i, sizeof(l));
float alpha;
read_element(&alpha, args[2], i, sizeof(alpha));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_peclet_f32(v, l, alpha, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_stanton(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxDOUBLE_CLASS, 0);
count = array_count(count, args[3]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double h;
read_element(&h, args[0], i, sizeof(h));
double rho;
read_element(&rho, args[1], i, sizeof(rho));
double v;
read_element(&v, args[2], i, sizeof(v));
double cp;
read_element(&cp, args[3], i, sizeof(cp));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_stanton(h, rho, v, cp, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_stanton_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxSINGLE_CLASS, 0);
count = array_count(count, args[3]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float h;
read_element(&h, args[0], i, sizeof(h));
float rho;
read_element(&rho, args[1], i, sizeof(rho));
float v;
read_element(&v, args[2], i, sizeof(v));
float cp;
read_element(&cp, args[3], i, sizeof(cp));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_stanton_f32(h, rho, v, cp, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_fourier(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double alpha;
read_element(&alpha, args[0], i, sizeof(alpha));
double t;
read_element(&t, args[1], i, sizeof(t));
double l;
read_element(&l, args[2], i, sizeof(l));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_fourier(alpha, t, l, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_fourier_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float alpha;
read_element(&alpha, args[0], i, sizeof(alpha));
float t;
read_element(&t, args[1], i, sizeof(t));
float l;
read_element(&l, args[2], i, sizeof(l));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_fourier_f32(alpha, t, l, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_schmidt(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double nu;
read_element(&nu, args[0], i, sizeof(nu));
double d;
read_element(&d, args[1], i, sizeof(d));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_schmidt(nu, d, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_schmidt_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float nu;
read_element(&nu, args[0], i, sizeof(nu));
float d;
read_element(&d, args[1], i, sizeof(d));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_schmidt_f32(nu, d, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_sherwood(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double hm;
read_element(&hm, args[0], i, sizeof(hm));
double l;
read_element(&l, args[1], i, sizeof(l));
double d;
read_element(&d, args[2], i, sizeof(d));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_sherwood(hm, l, d, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_sherwood_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float hm;
read_element(&hm, args[0], i, sizeof(hm));
float l;
read_element(&l, args[1], i, sizeof(l));
float d;
read_element(&d, args[2], i, sizeof(d));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_sherwood_f32(hm, l, d, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_lewis(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double alpha;
read_element(&alpha, args[0], i, sizeof(alpha));
double d;
read_element(&d, args[1], i, sizeof(d));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_lewis(alpha, d, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_lewis_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float alpha;
read_element(&alpha, args[0], i, sizeof(alpha));
float d;
read_element(&d, args[1], i, sizeof(d));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_lewis_f32(alpha, d, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_mass_peclet(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double v;
read_element(&v, args[0], i, sizeof(v));
double l;
read_element(&l, args[1], i, sizeof(l));
double d;
read_element(&d, args[2], i, sizeof(d));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_mass_peclet(v, l, d, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_mass_peclet_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float v;
read_element(&v, args[0], i, sizeof(v));
float l;
read_element(&l, args[1], i, sizeof(l));
float d;
read_element(&d, args[2], i, sizeof(d));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_mass_peclet_f32(v, l, d, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_grashof(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 5);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxDOUBLE_CLASS, 0);
count = array_count(count, args[3]);
require_value(args[4], mxDOUBLE_CLASS, 0);
count = array_count(count, args[4]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double g;
read_element(&g, args[0], i, sizeof(g));
double beta;
read_element(&beta, args[1], i, sizeof(beta));
double dt;
read_element(&dt, args[2], i, sizeof(dt));
double l;
read_element(&l, args[3], i, sizeof(l));
double nu;
read_element(&nu, args[4], i, sizeof(nu));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_grashof(g, beta, dt, l, nu, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_grashof_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 5);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxSINGLE_CLASS, 0);
count = array_count(count, args[3]);
require_value(args[4], mxSINGLE_CLASS, 0);
count = array_count(count, args[4]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float g;
read_element(&g, args[0], i, sizeof(g));
float beta;
read_element(&beta, args[1], i, sizeof(beta));
float dt;
read_element(&dt, args[2], i, sizeof(dt));
float l;
read_element(&l, args[3], i, sizeof(l));
float nu;
read_element(&nu, args[4], i, sizeof(nu));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_grashof_f32(g, beta, dt, l, nu, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_rayleigh(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 6);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxDOUBLE_CLASS, 0);
count = array_count(count, args[3]);
require_value(args[4], mxDOUBLE_CLASS, 0);
count = array_count(count, args[4]);
require_value(args[5], mxDOUBLE_CLASS, 0);
count = array_count(count, args[5]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double g;
read_element(&g, args[0], i, sizeof(g));
double beta;
read_element(&beta, args[1], i, sizeof(beta));
double dt;
read_element(&dt, args[2], i, sizeof(dt));
double l;
read_element(&l, args[3], i, sizeof(l));
double nu;
read_element(&nu, args[4], i, sizeof(nu));
double alpha;
read_element(&alpha, args[5], i, sizeof(alpha));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_rayleigh(g, beta, dt, l, nu, alpha, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_rayleigh_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 6);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxSINGLE_CLASS, 0);
count = array_count(count, args[3]);
require_value(args[4], mxSINGLE_CLASS, 0);
count = array_count(count, args[4]);
require_value(args[5], mxSINGLE_CLASS, 0);
count = array_count(count, args[5]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float g;
read_element(&g, args[0], i, sizeof(g));
float beta;
read_element(&beta, args[1], i, sizeof(beta));
float dt;
read_element(&dt, args[2], i, sizeof(dt));
float l;
read_element(&l, args[3], i, sizeof(l));
float nu;
read_element(&nu, args[4], i, sizeof(nu));
float alpha;
read_element(&alpha, args[5], i, sizeof(alpha));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_rayleigh_f32(g, beta, dt, l, nu, alpha, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_richardson(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 5);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxDOUBLE_CLASS, 0);
count = array_count(count, args[3]);
require_value(args[4], mxDOUBLE_CLASS, 0);
count = array_count(count, args[4]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double g;
read_element(&g, args[0], i, sizeof(g));
double beta;
read_element(&beta, args[1], i, sizeof(beta));
double dt;
read_element(&dt, args[2], i, sizeof(dt));
double l;
read_element(&l, args[3], i, sizeof(l));
double v;
read_element(&v, args[4], i, sizeof(v));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_richardson(g, beta, dt, l, v, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_richardson_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 5);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxSINGLE_CLASS, 0);
count = array_count(count, args[3]);
require_value(args[4], mxSINGLE_CLASS, 0);
count = array_count(count, args[4]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float g;
read_element(&g, args[0], i, sizeof(g));
float beta;
read_element(&beta, args[1], i, sizeof(beta));
float dt;
read_element(&dt, args[2], i, sizeof(dt));
float l;
read_element(&l, args[3], i, sizeof(l));
float v;
read_element(&v, args[4], i, sizeof(v));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_richardson_f32(g, beta, dt, l, v, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_eckert(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double v;
read_element(&v, args[0], i, sizeof(v));
double cp;
read_element(&cp, args[1], i, sizeof(cp));
double dt;
read_element(&dt, args[2], i, sizeof(dt));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_eckert(v, cp, dt, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_eckert_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float v;
read_element(&v, args[0], i, sizeof(v));
float cp;
read_element(&cp, args[1], i, sizeof(cp));
float dt;
read_element(&dt, args[2], i, sizeof(dt));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_eckert_f32(v, cp, dt, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_echelon_form(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 1);
size_t vars_len = vector_length(args[0]);
require_value(args[0], mxSTRUCT_CLASS, 0);
rm_dimensional_dimension *vars = mxCalloc(vars_len + 1, sizeof(rm_dimensional_dimension));
for (mwIndex i = 0; i < (mwIndex)vars_len; ++i) {
vars[i] = unpack_at_rm_dimensional_dimension(args[0], i);
}
rm_dimensional_echelon result;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_echelon_form(vars, vars_len, &result, &detail);
mxFree(vars);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
mxArray *out = pack_rm_dimensional_echelon(&result);
return out; }
static mxArray *call_rank(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 1);
size_t vars_len = vector_length(args[0]);
require_value(args[0], mxSTRUCT_CLASS, 0);
rm_dimensional_dimension *vars = mxCalloc(vars_len + 1, sizeof(rm_dimensional_dimension));
for (mwIndex i = 0; i < (mwIndex)vars_len; ++i) {
vars[i] = unpack_at_rm_dimensional_dimension(args[0], i);
}
size_t result;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_rank(vars, vars_len, &result, &detail);
mxFree(vars);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
mxArray *out = mxCreateNumericMatrix((mwSize)(1), 1,
mxUINT64_CLASS, mxREAL);
for (mwIndex i = 0; i < (mwIndex)(1); ++i) {
uint64_t value = result;
memcpy((char *)mxGetData(out) + (size_t)i * sizeof(value),
&value, sizeof(value)); }
return out; }
static mxArray *call_product_dimension(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t vars_len = vector_length(args[0]);
require_value(args[0], mxSTRUCT_CLASS, 0);
rm_dimensional_dimension *vars = mxCalloc(vars_len + 1, sizeof(rm_dimensional_dimension));
for (mwIndex i = 0; i < (mwIndex)vars_len; ++i) {
vars[i] = unpack_at_rm_dimensional_dimension(args[0], i);
}
size_t exponents_len = vector_length(args[1]);
require_value(args[1], mxINT64_CLASS, 0);
int64_t *exponents = mxCalloc(exponents_len + 1, sizeof(int64_t));
for (mwIndex i = 0; i < (mwIndex)exponents_len; ++i) {
read_element(&exponents[i], args[1], (size_t)i, sizeof(int64_t));
}
rm_dimensional_dimension result;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_product_dimension(vars, vars_len, exponents, exponents_len, &result, &detail);
mxFree(vars);
mxFree(exponents);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
mxArray *out = pack_rm_dimensional_dimension(&result);
return out; }
static mxArray *call_nullspace_basis(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 1);
size_t vars_len = vector_length(args[0]);
require_value(args[0], mxSTRUCT_CLASS, 0);
rm_dimensional_dimension *vars = mxCalloc(vars_len + 1, sizeof(rm_dimensional_dimension));
for (mwIndex i = 0; i < (mwIndex)vars_len; ++i) {
vars[i] = unpack_at_rm_dimensional_dimension(args[0], i);
}
int64_t result[RM_DIMENSIONAL_MAX_VARIABLES][RM_DIMENSIONAL_MAX_VARIABLES];
size_t written;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_nullspace_basis(vars, vars_len, result, RM_DIMENSIONAL_MAX_VARIABLES, &written, &detail);
mxFree(vars);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
mxArray *out = mxCreateNumericMatrix((mwSize)(written * RM_DIMENSIONAL_MAX_VARIABLES), 1,
mxINT64_CLASS, mxREAL);
memcpy(mxGetData(out), &result, (written * RM_DIMENSIONAL_MAX_VARIABLES) * sizeof(int64_t));
return out; }
static mxArray *call_default_repeating(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 1);
size_t vars_len = vector_length(args[0]);
require_value(args[0], mxSTRUCT_CLASS, 0);
rm_dimensional_dimension *vars = mxCalloc(vars_len + 1, sizeof(rm_dimensional_dimension));
for (mwIndex i = 0; i < (mwIndex)vars_len; ++i) {
vars[i] = unpack_at_rm_dimensional_dimension(args[0], i);
}
size_t result[RM_DIMENSIONAL_MAX_VARIABLES];
size_t written;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_default_repeating(vars, vars_len, result, RM_DIMENSIONAL_MAX_VARIABLES, &written, &detail);
mxFree(vars);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
mxArray *out = mxCreateNumericMatrix((mwSize)(written), 1,
mxUINT64_CLASS, mxREAL);
for (mwIndex i = 0; i < (mwIndex)(written); ++i) {
uint64_t value = result[i];
memcpy((char *)mxGetData(out) + (size_t)i * sizeof(value),
&value, sizeof(value)); }
return out; }
static mxArray *call_pi_groups(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t vars_len = vector_length(args[0]);
require_value(args[0], mxSTRUCT_CLASS, 0);
rm_dimensional_dimension *vars = mxCalloc(vars_len + 1, sizeof(rm_dimensional_dimension));
for (mwIndex i = 0; i < (mwIndex)vars_len; ++i) {
vars[i] = unpack_at_rm_dimensional_dimension(args[0], i);
}
size_t repeating_len = vector_length(args[1]);
require_value(args[1], mxUINT64_CLASS, 0);
size_t *repeating = mxCalloc(repeating_len + 1, sizeof(size_t));
for (mwIndex i = 0; i < (mwIndex)repeating_len; ++i) {
repeating[i] = read_size(args[1], i);
}
rm_dimensional_rational result[RM_DIMENSIONAL_MAX_VARIABLES][RM_DIMENSIONAL_MAX_VARIABLES];
size_t written;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_pi_groups(vars, vars_len, repeating, repeating_len, result, RM_DIMENSIONAL_MAX_VARIABLES, &written, &detail);
mxFree(vars);
mxFree(repeating);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
const char *fields[] = {"num", "den"};
mxArray *out = mxCreateStructMatrix(
(mwSize)(written * RM_DIMENSIONAL_MAX_VARIABLES), 1, 2, fields);
for (mwIndex i = 0; i < (mwIndex)written; ++i) {
for (mwIndex j = 0; j < RM_DIMENSIONAL_MAX_VARIABLES; ++j) {
mxArray *item = pack_rm_dimensional_rational(&result[i][j]);
for (int k = 0; k < 2; ++k) {
mxSetField(out, i * RM_DIMENSIONAL_MAX_VARIABLES + j, fields[k],
mxDuplicateArray(mxGetField(item, 0, fields[k]))); } mxDestroyArray(item); } }
return out; }
static mxArray *call_dimension_product(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t count = 1;
rm_dimensional_dimension a = unpack_rm_dimensional_dimension(args[0]);
rm_dimensional_dimension b = unpack_rm_dimensional_dimension(args[1]);
mxArray *out = NULL;
for (size_t i = 0; i < count; ++i) {
rm_dimensional_dimension result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_dimension_product(&a, &b, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
out = pack_rm_dimensional_dimension(&result);
}
return out; }
static mxArray *call_dimension_quotient(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t count = 1;
rm_dimensional_dimension a = unpack_rm_dimensional_dimension(args[0]);
rm_dimensional_dimension b = unpack_rm_dimensional_dimension(args[1]);
mxArray *out = NULL;
for (size_t i = 0; i < count; ++i) {
rm_dimensional_dimension result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_dimension_quotient(&a, &b, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
out = pack_rm_dimensional_dimension(&result);
}
return out; }
static mxArray *call_dimension_power(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t count = 1;
rm_dimensional_dimension a = unpack_rm_dimensional_dimension(args[0]);
require_value(args[1], mxINT32_CLASS, 1);
count = array_count(count, args[1]);
mxArray *out = NULL;
for (size_t i = 0; i < count; ++i) {
int32_t k;
read_element(&k, args[1], i, sizeof(k));
rm_dimensional_dimension result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_dimension_power(&a, k, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
out = pack_rm_dimensional_dimension(&result);
}
return out; }
static mxArray *call_rational_new(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t count = 1;
require_value(args[0], mxINT64_CLASS, 1);
count = array_count(count, args[0]);
require_value(args[1], mxINT64_CLASS, 1);
count = array_count(count, args[1]);
mxArray *out = NULL;
for (size_t i = 0; i < count; ++i) {
int64_t num;
read_element(&num, args[0], i, sizeof(num));
int64_t den;
read_element(&den, args[1], i, sizeof(den));
rm_dimensional_rational result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_rational_new(num, den, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
out = pack_rm_dimensional_rational(&result);
}
return out; }
static mxArray *call_rational_checked_add(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t count = 1;
rm_dimensional_rational a = unpack_rm_dimensional_rational(args[0]);
rm_dimensional_rational b = unpack_rm_dimensional_rational(args[1]);
mxArray *out = NULL;
for (size_t i = 0; i < count; ++i) {
rm_dimensional_rational result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_rational_checked_add(&a, &b, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
out = pack_rm_dimensional_rational(&result);
}
return out; }
static mxArray *call_rational_checked_sub(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t count = 1;
rm_dimensional_rational a = unpack_rm_dimensional_rational(args[0]);
rm_dimensional_rational b = unpack_rm_dimensional_rational(args[1]);
mxArray *out = NULL;
for (size_t i = 0; i < count; ++i) {
rm_dimensional_rational result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_rational_checked_sub(&a, &b, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
out = pack_rm_dimensional_rational(&result);
}
return out; }
static mxArray *call_rational_checked_mul(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t count = 1;
rm_dimensional_rational a = unpack_rm_dimensional_rational(args[0]);
rm_dimensional_rational b = unpack_rm_dimensional_rational(args[1]);
mxArray *out = NULL;
for (size_t i = 0; i < count; ++i) {
rm_dimensional_rational result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_rational_checked_mul(&a, &b, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
out = pack_rm_dimensional_rational(&result);
}
return out; }
static mxArray *call_rational_checked_div(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t count = 1;
rm_dimensional_rational a = unpack_rm_dimensional_rational(args[0]);
rm_dimensional_rational b = unpack_rm_dimensional_rational(args[1]);
mxArray *out = NULL;
for (size_t i = 0; i < count; ++i) {
rm_dimensional_rational result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_rational_checked_div(&a, &b, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
out = pack_rm_dimensional_rational(&result);
}
return out; }
static mxArray *call_rational_checked_neg(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 1);
size_t count = 1;
rm_dimensional_rational a = unpack_rm_dimensional_rational(args[0]);
mxArray *out = NULL;
for (size_t i = 0; i < count; ++i) {
rm_dimensional_rational result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_rational_checked_neg(&a, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
out = pack_rm_dimensional_rational(&result);
}
return out; }
static mxArray *call_format_dimension(int nrhs, const mxArray *args[], mxArray **fault) {
if (nrhs != 1 && nrhs != 2) { require_count(nrhs, 1); }
size_t capacity = RM_DIMENSIONAL_TEXT_SIZE;
if (nrhs == 2) { require_value(args[1], mxUINT64_CLASS, 1);
size_t requested = read_size(args[1], 0);
if (requested < capacity) { capacity = requested; } }
rm_dimensional_dimension d = unpack_rm_dimensional_dimension(args[0]);
char buf[RM_DIMENSIONAL_TEXT_SIZE]; size_t written;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_format_dimension(&d, buf, capacity,
&written, &detail), &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
mxArray *out = mxCreateString(buf);
mxSetM(out, (mwSize)written); mxSetN(out, 1); return out; }
static mxArray *call_parse_dimension(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 1);
size_t text_len = vector_length(args[0]);
require_value(args[0], mxCHAR_CLASS, 0);
for (mwIndex i = 0; i < (mwIndex)text_len; ++i) {
if (mxGetChars(args[0])[i] == 0) {
mexErrMsgIdAndTxt("ricemath:dimensional:invalid_input", "Embedded null"); } }
char *text = mxArrayToString(args[0]);
if (text == NULL) {
mexErrMsgIdAndTxt("ricemath:dimensional:invalid_input", "Invalid text"); }
text_len = strlen(text);
rm_dimensional_dimension result;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_parse_dimension(text, text_len, &result, &detail);
mxFree(text);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
mxArray *out = pack_rm_dimensional_dimension(&result);
return out; }
static mxArray *call_find(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 1);
size_t symbol_len = vector_length(args[0]);
require_value(args[0], mxCHAR_CLASS, 0);
for (mwIndex i = 0; i < (mwIndex)symbol_len; ++i) {
if (mxGetChars(args[0])[i] == 0) {
mexErrMsgIdAndTxt("ricemath:dimensional:invalid_input", "Embedded null"); } }
char *symbol = mxArrayToString(args[0]);
if (symbol == NULL) {
mexErrMsgIdAndTxt("ricemath:dimensional:invalid_input", "Invalid text"); }
symbol_len = strlen(symbol);
rm_dimensional_number result;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_find(symbol, symbol_len, &result, &detail);
mxFree(symbol);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
mxArray *out = pack_rm_dimensional_number(&result);
return out; }
static mxArray *call_catalog(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 1);
size_t count = 1;
require_value(args[0], mxUINT64_CLASS, 1);
count = array_count(count, args[0]);
mxArray *out = NULL;
for (size_t i = 0; i < count; ++i) {
size_t index;
read_element(&index, args[0], i, sizeof(index));
rm_dimensional_number result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_catalog(index, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
out = pack_rm_dimensional_number(&result);
}
return out; }
static mxArray *call_archimedes(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 5);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxDOUBLE_CLASS, 0);
count = array_count(count, args[3]);
require_value(args[4], mxDOUBLE_CLASS, 0);
count = array_count(count, args[4]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double rho;
read_element(&rho, args[0], i, sizeof(rho));
double drho;
read_element(&drho, args[1], i, sizeof(drho));
double g;
read_element(&g, args[2], i, sizeof(g));
double l;
read_element(&l, args[3], i, sizeof(l));
double mu;
read_element(&mu, args[4], i, sizeof(mu));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_archimedes(rho, drho, g, l, mu, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_archimedes_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 5);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxSINGLE_CLASS, 0);
count = array_count(count, args[3]);
require_value(args[4], mxSINGLE_CLASS, 0);
count = array_count(count, args[4]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float rho;
read_element(&rho, args[0], i, sizeof(rho));
float drho;
read_element(&drho, args[1], i, sizeof(drho));
float g;
read_element(&g, args[2], i, sizeof(g));
float l;
read_element(&l, args[3], i, sizeof(l));
float mu;
read_element(&mu, args[4], i, sizeof(mu));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_archimedes_f32(rho, drho, g, l, mu, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_galilei(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double g;
read_element(&g, args[0], i, sizeof(g));
double l;
read_element(&l, args[1], i, sizeof(l));
double nu;
read_element(&nu, args[2], i, sizeof(nu));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_galilei(g, l, nu, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_galilei_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float g;
read_element(&g, args[0], i, sizeof(g));
float l;
read_element(&l, args[1], i, sizeof(l));
float nu;
read_element(&nu, args[2], i, sizeof(nu));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_galilei_f32(g, l, nu, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_morton(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 5);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxDOUBLE_CLASS, 0);
count = array_count(count, args[3]);
require_value(args[4], mxDOUBLE_CLASS, 0);
count = array_count(count, args[4]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double g;
read_element(&g, args[0], i, sizeof(g));
double mu;
read_element(&mu, args[1], i, sizeof(mu));
double drho;
read_element(&drho, args[2], i, sizeof(drho));
double rho;
read_element(&rho, args[3], i, sizeof(rho));
double sigma;
read_element(&sigma, args[4], i, sizeof(sigma));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_morton(g, mu, drho, rho, sigma, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_morton_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 5);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxSINGLE_CLASS, 0);
count = array_count(count, args[3]);
require_value(args[4], mxSINGLE_CLASS, 0);
count = array_count(count, args[4]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float g;
read_element(&g, args[0], i, sizeof(g));
float mu;
read_element(&mu, args[1], i, sizeof(mu));
float drho;
read_element(&drho, args[2], i, sizeof(drho));
float rho;
read_element(&rho, args[3], i, sizeof(rho));
float sigma;
read_element(&sigma, args[4], i, sizeof(sigma));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_morton_f32(g, mu, drho, rho, sigma, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_ohnesorge(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxDOUBLE_CLASS, 0);
count = array_count(count, args[3]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double mu;
read_element(&mu, args[0], i, sizeof(mu));
double rho;
read_element(&rho, args[1], i, sizeof(rho));
double sigma;
read_element(&sigma, args[2], i, sizeof(sigma));
double l;
read_element(&l, args[3], i, sizeof(l));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_ohnesorge(mu, rho, sigma, l, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_ohnesorge_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxSINGLE_CLASS, 0);
count = array_count(count, args[3]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float mu;
read_element(&mu, args[0], i, sizeof(mu));
float rho;
read_element(&rho, args[1], i, sizeof(rho));
float sigma;
read_element(&sigma, args[2], i, sizeof(sigma));
float l;
read_element(&l, args[3], i, sizeof(l));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_ohnesorge_f32(mu, rho, sigma, l, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_dean(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 5);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxDOUBLE_CLASS, 0);
count = array_count(count, args[3]);
require_value(args[4], mxDOUBLE_CLASS, 0);
count = array_count(count, args[4]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double rho;
read_element(&rho, args[0], i, sizeof(rho));
double v;
read_element(&v, args[1], i, sizeof(v));
double d;
read_element(&d, args[2], i, sizeof(d));
double mu;
read_element(&mu, args[3], i, sizeof(mu));
double dc;
read_element(&dc, args[4], i, sizeof(dc));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_dean(rho, v, d, mu, dc, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_dean_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 5);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxSINGLE_CLASS, 0);
count = array_count(count, args[3]);
require_value(args[4], mxSINGLE_CLASS, 0);
count = array_count(count, args[4]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float rho;
read_element(&rho, args[0], i, sizeof(rho));
float v;
read_element(&v, args[1], i, sizeof(v));
float d;
read_element(&d, args[2], i, sizeof(d));
float mu;
read_element(&mu, args[3], i, sizeof(mu));
float dc;
read_element(&dc, args[4], i, sizeof(dc));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_dean_f32(rho, v, d, mu, dc, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_rossby(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double v;
read_element(&v, args[0], i, sizeof(v));
double f;
read_element(&f, args[1], i, sizeof(f));
double l;
read_element(&l, args[2], i, sizeof(l));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_rossby(v, f, l, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_rossby_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float v;
read_element(&v, args[0], i, sizeof(v));
float f;
read_element(&f, args[1], i, sizeof(f));
float l;
read_element(&l, args[2], i, sizeof(l));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_rossby_f32(v, f, l, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_ekman(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double nu;
read_element(&nu, args[0], i, sizeof(nu));
double f;
read_element(&f, args[1], i, sizeof(f));
double l;
read_element(&l, args[2], i, sizeof(l));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_ekman(nu, f, l, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_ekman_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float nu;
read_element(&nu, args[0], i, sizeof(nu));
float f;
read_element(&f, args[1], i, sizeof(f));
float l;
read_element(&l, args[2], i, sizeof(l));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_ekman_f32(nu, f, l, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_cauchy(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double rho;
read_element(&rho, args[0], i, sizeof(rho));
double v;
read_element(&v, args[1], i, sizeof(v));
double k_bulk;
read_element(&k_bulk, args[2], i, sizeof(k_bulk));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_cauchy(rho, v, k_bulk, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_cauchy_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float rho;
read_element(&rho, args[0], i, sizeof(rho));
float v;
read_element(&v, args[1], i, sizeof(v));
float k_bulk;
read_element(&k_bulk, args[2], i, sizeof(k_bulk));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_cauchy_f32(rho, v, k_bulk, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_stokes_number(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double tau;
read_element(&tau, args[0], i, sizeof(tau));
double v;
read_element(&v, args[1], i, sizeof(v));
double l;
read_element(&l, args[2], i, sizeof(l));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_stokes_number(tau, v, l, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_stokes_number_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float tau;
read_element(&tau, args[0], i, sizeof(tau));
float v;
read_element(&v, args[1], i, sizeof(v));
float l;
read_element(&l, args[2], i, sizeof(l));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_stokes_number_f32(tau, v, l, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_hartmann(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxDOUBLE_CLASS, 0);
count = array_count(count, args[3]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double b;
read_element(&b, args[0], i, sizeof(b));
double l;
read_element(&l, args[1], i, sizeof(l));
double sigma_e;
read_element(&sigma_e, args[2], i, sizeof(sigma_e));
double mu;
read_element(&mu, args[3], i, sizeof(mu));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_hartmann(b, l, sigma_e, mu, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_hartmann_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxSINGLE_CLASS, 0);
count = array_count(count, args[3]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float b;
read_element(&b, args[0], i, sizeof(b));
float l;
read_element(&l, args[1], i, sizeof(l));
float sigma_e;
read_element(&sigma_e, args[2], i, sizeof(sigma_e));
float mu;
read_element(&mu, args[3], i, sizeof(mu));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_hartmann_f32(b, l, sigma_e, mu, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_jakob(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double cp;
read_element(&cp, args[0], i, sizeof(cp));
double dt;
read_element(&dt, args[1], i, sizeof(dt));
double h_fg;
read_element(&h_fg, args[2], i, sizeof(h_fg));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_jakob(cp, dt, h_fg, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_jakob_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float cp;
read_element(&cp, args[0], i, sizeof(cp));
float dt;
read_element(&dt, args[1], i, sizeof(dt));
float h_fg;
read_element(&h_fg, args[2], i, sizeof(h_fg));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_jakob_f32(cp, dt, h_fg, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_stefan(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double cp;
read_element(&cp, args[0], i, sizeof(cp));
double dt;
read_element(&dt, args[1], i, sizeof(dt));
double l_f;
read_element(&l_f, args[2], i, sizeof(l_f));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_stefan(cp, dt, l_f, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_stefan_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float cp;
read_element(&cp, args[0], i, sizeof(cp));
float dt;
read_element(&dt, args[1], i, sizeof(dt));
float l_f;
read_element(&l_f, args[2], i, sizeof(l_f));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_stefan_f32(cp, dt, l_f, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_graetz(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxDOUBLE_CLASS, 0);
count = array_count(count, args[3]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double v;
read_element(&v, args[0], i, sizeof(v));
double d;
read_element(&d, args[1], i, sizeof(d));
double x;
read_element(&x, args[2], i, sizeof(x));
double alpha;
read_element(&alpha, args[3], i, sizeof(alpha));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_graetz(v, d, x, alpha, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_graetz_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
require_value(args[3], mxSINGLE_CLASS, 0);
count = array_count(count, args[3]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float v;
read_element(&v, args[0], i, sizeof(v));
float d;
read_element(&d, args[1], i, sizeof(d));
float x;
read_element(&x, args[2], i, sizeof(x));
float alpha;
read_element(&alpha, args[3], i, sizeof(alpha));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_graetz_f32(v, d, x, alpha, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_boiling(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double q;
read_element(&q, args[0], i, sizeof(q));
double mass_flux;
read_element(&mass_flux, args[1], i, sizeof(mass_flux));
double h_fg;
read_element(&h_fg, args[2], i, sizeof(h_fg));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_boiling(q, mass_flux, h_fg, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_boiling_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float q;
read_element(&q, args[0], i, sizeof(q));
float mass_flux;
read_element(&mass_flux, args[1], i, sizeof(mass_flux));
float h_fg;
read_element(&h_fg, args[2], i, sizeof(h_fg));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_boiling_f32(q, mass_flux, h_fg, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_damkohler(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double k;
read_element(&k, args[0], i, sizeof(k));
double l;
read_element(&l, args[1], i, sizeof(l));
double v;
read_element(&v, args[2], i, sizeof(v));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_damkohler(k, l, v, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_damkohler_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float k;
read_element(&k, args[0], i, sizeof(k));
float l;
read_element(&l, args[1], i, sizeof(l));
float v;
read_element(&v, args[2], i, sizeof(v));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_damkohler_f32(k, l, v, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_thiele_modulus(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double l;
read_element(&l, args[0], i, sizeof(l));
double k;
read_element(&k, args[1], i, sizeof(k));
double d;
read_element(&d, args[2], i, sizeof(d));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_thiele_modulus(l, k, d, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_thiele_modulus_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float l;
read_element(&l, args[0], i, sizeof(l));
float k;
read_element(&k, args[1], i, sizeof(k));
float d;
read_element(&d, args[2], i, sizeof(d));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_thiele_modulus_f32(l, k, d, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_mass_stanton(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double hm;
read_element(&hm, args[0], i, sizeof(hm));
double v;
read_element(&v, args[1], i, sizeof(v));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_mass_stanton(hm, v, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_mass_stanton_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float hm;
read_element(&hm, args[0], i, sizeof(hm));
float v;
read_element(&v, args[1], i, sizeof(v));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_mass_stanton_f32(hm, v, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_mass_biot(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxDOUBLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxDOUBLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxDOUBLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxDOUBLE_CLASS);
for (size_t i = 0; i < count; ++i) {
double hm;
read_element(&hm, args[0], i, sizeof(hm));
double l;
read_element(&l, args[1], i, sizeof(l));
double d;
read_element(&d, args[2], i, sizeof(d));
double result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_mass_biot(hm, l, d, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_mass_biot_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 3);
size_t count = 1;
require_value(args[0], mxSINGLE_CLASS, 0);
count = array_count(count, args[0]);
require_value(args[1], mxSINGLE_CLASS, 0);
count = array_count(count, args[1]);
require_value(args[2], mxSINGLE_CLASS, 0);
count = array_count(count, args[2]);
mxArray *out = array_output(nrhs, args, mxSINGLE_CLASS);
for (size_t i = 0; i < count; ++i) {
float hm;
read_element(&hm, args[0], i, sizeof(hm));
float l;
read_element(&l, args[1], i, sizeof(l));
float d;
read_element(&d, args[2], i, sizeof(d));
float result;
rm_dimensional_error_detail detail;
if (check_status(rm_dimensional_mass_biot_f32(hm, l, d, &result, &detail), &detail, fault)) { if (out != NULL) { mxDestroyArray(out); } return mxCreateDoubleMatrix(0, 0, mxREAL); }
memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));
}
return out; }
static mxArray *call_repeating_by_preference(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t vars_len = vector_length(args[0]);
require_value(args[0], mxSTRUCT_CLASS, 0);
rm_dimensional_dimension *vars = mxCalloc(vars_len + 1, sizeof(rm_dimensional_dimension));
for (mwIndex i = 0; i < (mwIndex)vars_len; ++i) {
vars[i] = unpack_at_rm_dimensional_dimension(args[0], i);
}
size_t order_len = vector_length(args[1]);
require_value(args[1], mxUINT64_CLASS, 0);
size_t *order = mxCalloc(order_len + 1, sizeof(size_t));
for (mwIndex i = 0; i < (mwIndex)order_len; ++i) {
order[i] = read_size(args[1], i);
}
size_t result[RM_DIMENSIONAL_MAX_VARIABLES];
size_t written;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_repeating_by_preference(vars, vars_len, order, order_len, result, RM_DIMENSIONAL_MAX_VARIABLES, &written, &detail);
mxFree(vars);
mxFree(order);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
mxArray *out = mxCreateNumericMatrix((mwSize)(written), 1,
mxUINT64_CLASS, mxREAL);
for (mwIndex i = 0; i < (mwIndex)(written); ++i) {
uint64_t value = result[i];
memcpy((char *)mxGetData(out) + (size_t)i * sizeof(value),
&value, sizeof(value)); }
return out; }
static mxArray *call_is_repeating_set(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t vars_len = vector_length(args[0]);
require_value(args[0], mxSTRUCT_CLASS, 0);
rm_dimensional_dimension *vars = mxCalloc(vars_len + 1, sizeof(rm_dimensional_dimension));
for (mwIndex i = 0; i < (mwIndex)vars_len; ++i) {
vars[i] = unpack_at_rm_dimensional_dimension(args[0], i);
}
size_t repeating_len = vector_length(args[1]);
require_value(args[1], mxUINT64_CLASS, 0);
size_t *repeating = mxCalloc(repeating_len + 1, sizeof(size_t));
for (mwIndex i = 0; i < (mwIndex)repeating_len; ++i) {
repeating[i] = read_size(args[1], i);
}
size_t result;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_is_repeating_set(vars, vars_len, repeating, repeating_len, &result, &detail);
mxFree(vars);
mxFree(repeating);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
mxArray *out = mxCreateNumericMatrix((mwSize)(1), 1,
mxUINT64_CLASS, mxREAL);
for (mwIndex i = 0; i < (mwIndex)(1); ++i) {
uint64_t value = result;
memcpy((char *)mxGetData(out) + (size_t)i * sizeof(value),
&value, sizeof(value)); }
return out; }
static mxArray *call_pi_value(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t group_len = vector_length(args[0]);
require_value(args[0], mxSTRUCT_CLASS, 0);
rm_dimensional_rational *group = mxCalloc(group_len + 1, sizeof(rm_dimensional_rational));
for (mwIndex i = 0; i < (mwIndex)group_len; ++i) {
group[i] = unpack_at_rm_dimensional_rational(args[0], i);
}
size_t values_len = vector_length(args[1]);
require_value(args[1], mxDOUBLE_CLASS, 0);
double *values = mxCalloc(values_len + 1, sizeof(double));
for (mwIndex i = 0; i < (mwIndex)values_len; ++i) {
read_element(&values[i], args[1], (size_t)i, sizeof(double));
}
double result;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_pi_value(group, group_len, values, values_len, &result, &detail);
mxFree(group);
mxFree(values);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
mxArray *out = mxCreateNumericMatrix((mwSize)(1), 1,
mxDOUBLE_CLASS, mxREAL);
memcpy(mxGetData(out), &result, (1) * sizeof(double));
return out; }
static mxArray *call_pi_value_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 2);
size_t group_len = vector_length(args[0]);
require_value(args[0], mxSTRUCT_CLASS, 0);
rm_dimensional_rational *group = mxCalloc(group_len + 1, sizeof(rm_dimensional_rational));
for (mwIndex i = 0; i < (mwIndex)group_len; ++i) {
group[i] = unpack_at_rm_dimensional_rational(args[0], i);
}
size_t values_len = vector_length(args[1]);
require_value(args[1], mxSINGLE_CLASS, 0);
float *values = mxCalloc(values_len + 1, sizeof(float));
for (mwIndex i = 0; i < (mwIndex)values_len; ++i) {
read_element(&values[i], args[1], (size_t)i, sizeof(float));
}
float result;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_pi_value_f32(group, group_len, values, values_len, &result, &detail);
mxFree(group);
mxFree(values);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
mxArray *out = mxCreateNumericMatrix((mwSize)(1), 1,
mxSINGLE_CLASS, mxREAL);
memcpy(mxGetData(out), &result, (1) * sizeof(float));
return out; }
static mxArray *call_prototype_value(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
size_t group_len = vector_length(args[0]);
require_value(args[0], mxSTRUCT_CLASS, 0);
rm_dimensional_rational *group = mxCalloc(group_len + 1, sizeof(rm_dimensional_rational));
for (mwIndex i = 0; i < (mwIndex)group_len; ++i) {
group[i] = unpack_at_rm_dimensional_rational(args[0], i);
}
size_t model_len = vector_length(args[1]);
require_value(args[1], mxDOUBLE_CLASS, 0);
double *model = mxCalloc(model_len + 1, sizeof(double));
for (mwIndex i = 0; i < (mwIndex)model_len; ++i) {
read_element(&model[i], args[1], (size_t)i, sizeof(double));
}
size_t prototype_len = vector_length(args[2]);
require_value(args[2], mxDOUBLE_CLASS, 0);
double *prototype = mxCalloc(prototype_len + 1, sizeof(double));
for (mwIndex i = 0; i < (mwIndex)prototype_len; ++i) {
read_element(&prototype[i], args[2], (size_t)i, sizeof(double));
}
require_value(args[3], mxUINT64_CLASS, 1);
size_t unknown = read_size(args[3], 0);
double result;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_prototype_value(group, group_len, model, model_len, prototype, prototype_len, unknown, &result, &detail);
mxFree(group);
mxFree(model);
mxFree(prototype);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
mxArray *out = mxCreateNumericMatrix((mwSize)(1), 1,
mxDOUBLE_CLASS, mxREAL);
memcpy(mxGetData(out), &result, (1) * sizeof(double));
return out; }
static mxArray *call_prototype_value_f32(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 4);
size_t group_len = vector_length(args[0]);
require_value(args[0], mxSTRUCT_CLASS, 0);
rm_dimensional_rational *group = mxCalloc(group_len + 1, sizeof(rm_dimensional_rational));
for (mwIndex i = 0; i < (mwIndex)group_len; ++i) {
group[i] = unpack_at_rm_dimensional_rational(args[0], i);
}
size_t model_len = vector_length(args[1]);
require_value(args[1], mxSINGLE_CLASS, 0);
float *model = mxCalloc(model_len + 1, sizeof(float));
for (mwIndex i = 0; i < (mwIndex)model_len; ++i) {
read_element(&model[i], args[1], (size_t)i, sizeof(float));
}
size_t prototype_len = vector_length(args[2]);
require_value(args[2], mxSINGLE_CLASS, 0);
float *prototype = mxCalloc(prototype_len + 1, sizeof(float));
for (mwIndex i = 0; i < (mwIndex)prototype_len; ++i) {
read_element(&prototype[i], args[2], (size_t)i, sizeof(float));
}
require_value(args[3], mxUINT64_CLASS, 1);
size_t unknown = read_size(args[3], 0);
float result;
rm_dimensional_error_detail detail;
int32_t status = rm_dimensional_prototype_value_f32(group, group_len, model, model_len, prototype, prototype_len, unknown, &result, &detail);
mxFree(group);
mxFree(model);
mxFree(prototype);
if (check_status(status, &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
mxArray *out = mxCreateNumericMatrix((mwSize)(1), 1,
mxSINGLE_CLASS, mxREAL);
memcpy(mxGetData(out), &result, (1) * sizeof(float));
return out; }
static mxArray *call_catalog_len(int nrhs, const mxArray *args[], mxArray **fault) {
require_count(nrhs, 0);
(void)args;
(void)fault;
uint64_t result = (uint64_t)rm_dimensional_catalog_len();
mxArray *out = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
memcpy(mxGetData(out), &result, sizeof(result));
return out; }
static const char *function_names[] = {"reynolds","reynolds_kinematic","mach","froude","euler","strouhal","knudsen","weber","capillary","bond","prandtl","nusselt","biot","peclet","stanton","fourier","schmidt","sherwood","lewis","mass_peclet","grashof","rayleigh","richardson","eckert","echelon_form","rank","product_dimension","nullspace_basis","default_repeating","pi_groups","dimension_product","dimension_quotient","dimension_power","rational_new","rational_checked_add","rational_checked_sub","rational_checked_mul","rational_checked_div","rational_checked_neg","format_dimension","parse_dimension","find","catalog","archimedes","galilei","morton","ohnesorge","dean","rossby","ekman","cauchy","stokes_number","hartmann","jakob","stefan","graetz","boiling","damkohler","thiele_modulus","mass_stanton","mass_biot","repeating_by_preference","is_repeating_set","pi_value","prototype_value","catalog_len","version"};
static mxArray *dispatch(const char *name, int nrhs, const mxArray *args[], mxArray **fault) {
if (strcmp(name, "reynolds") == 0) { return call_reynolds(nrhs, args, fault); }
if (strcmp(name, "reynolds_f32") == 0) { return call_reynolds_f32(nrhs, args, fault); }
if (strcmp(name, "reynolds_kinematic") == 0) { return call_reynolds_kinematic(nrhs, args, fault); }
if (strcmp(name, "reynolds_kinematic_f32") == 0) { return call_reynolds_kinematic_f32(nrhs, args, fault); }
if (strcmp(name, "mach") == 0) { return call_mach(nrhs, args, fault); }
if (strcmp(name, "mach_f32") == 0) { return call_mach_f32(nrhs, args, fault); }
if (strcmp(name, "froude") == 0) { return call_froude(nrhs, args, fault); }
if (strcmp(name, "froude_f32") == 0) { return call_froude_f32(nrhs, args, fault); }
if (strcmp(name, "euler") == 0) { return call_euler(nrhs, args, fault); }
if (strcmp(name, "euler_f32") == 0) { return call_euler_f32(nrhs, args, fault); }
if (strcmp(name, "strouhal") == 0) { return call_strouhal(nrhs, args, fault); }
if (strcmp(name, "strouhal_f32") == 0) { return call_strouhal_f32(nrhs, args, fault); }
if (strcmp(name, "knudsen") == 0) { return call_knudsen(nrhs, args, fault); }
if (strcmp(name, "knudsen_f32") == 0) { return call_knudsen_f32(nrhs, args, fault); }
if (strcmp(name, "weber") == 0) { return call_weber(nrhs, args, fault); }
if (strcmp(name, "weber_f32") == 0) { return call_weber_f32(nrhs, args, fault); }
if (strcmp(name, "capillary") == 0) { return call_capillary(nrhs, args, fault); }
if (strcmp(name, "capillary_f32") == 0) { return call_capillary_f32(nrhs, args, fault); }
if (strcmp(name, "bond") == 0) { return call_bond(nrhs, args, fault); }
if (strcmp(name, "bond_f32") == 0) { return call_bond_f32(nrhs, args, fault); }
if (strcmp(name, "prandtl") == 0) { return call_prandtl(nrhs, args, fault); }
if (strcmp(name, "prandtl_f32") == 0) { return call_prandtl_f32(nrhs, args, fault); }
if (strcmp(name, "nusselt") == 0) { return call_nusselt(nrhs, args, fault); }
if (strcmp(name, "nusselt_f32") == 0) { return call_nusselt_f32(nrhs, args, fault); }
if (strcmp(name, "biot") == 0) { return call_biot(nrhs, args, fault); }
if (strcmp(name, "biot_f32") == 0) { return call_biot_f32(nrhs, args, fault); }
if (strcmp(name, "peclet") == 0) { return call_peclet(nrhs, args, fault); }
if (strcmp(name, "peclet_f32") == 0) { return call_peclet_f32(nrhs, args, fault); }
if (strcmp(name, "stanton") == 0) { return call_stanton(nrhs, args, fault); }
if (strcmp(name, "stanton_f32") == 0) { return call_stanton_f32(nrhs, args, fault); }
if (strcmp(name, "fourier") == 0) { return call_fourier(nrhs, args, fault); }
if (strcmp(name, "fourier_f32") == 0) { return call_fourier_f32(nrhs, args, fault); }
if (strcmp(name, "schmidt") == 0) { return call_schmidt(nrhs, args, fault); }
if (strcmp(name, "schmidt_f32") == 0) { return call_schmidt_f32(nrhs, args, fault); }
if (strcmp(name, "sherwood") == 0) { return call_sherwood(nrhs, args, fault); }
if (strcmp(name, "sherwood_f32") == 0) { return call_sherwood_f32(nrhs, args, fault); }
if (strcmp(name, "lewis") == 0) { return call_lewis(nrhs, args, fault); }
if (strcmp(name, "lewis_f32") == 0) { return call_lewis_f32(nrhs, args, fault); }
if (strcmp(name, "mass_peclet") == 0) { return call_mass_peclet(nrhs, args, fault); }
if (strcmp(name, "mass_peclet_f32") == 0) { return call_mass_peclet_f32(nrhs, args, fault); }
if (strcmp(name, "grashof") == 0) { return call_grashof(nrhs, args, fault); }
if (strcmp(name, "grashof_f32") == 0) { return call_grashof_f32(nrhs, args, fault); }
if (strcmp(name, "rayleigh") == 0) { return call_rayleigh(nrhs, args, fault); }
if (strcmp(name, "rayleigh_f32") == 0) { return call_rayleigh_f32(nrhs, args, fault); }
if (strcmp(name, "richardson") == 0) { return call_richardson(nrhs, args, fault); }
if (strcmp(name, "richardson_f32") == 0) { return call_richardson_f32(nrhs, args, fault); }
if (strcmp(name, "eckert") == 0) { return call_eckert(nrhs, args, fault); }
if (strcmp(name, "eckert_f32") == 0) { return call_eckert_f32(nrhs, args, fault); }
if (strcmp(name, "echelon_form") == 0) { return call_echelon_form(nrhs, args, fault); }
if (strcmp(name, "rank") == 0) { return call_rank(nrhs, args, fault); }
if (strcmp(name, "product_dimension") == 0) { return call_product_dimension(nrhs, args, fault); }
if (strcmp(name, "nullspace_basis") == 0) { return call_nullspace_basis(nrhs, args, fault); }
if (strcmp(name, "default_repeating") == 0) { return call_default_repeating(nrhs, args, fault); }
if (strcmp(name, "pi_groups") == 0) { return call_pi_groups(nrhs, args, fault); }
if (strcmp(name, "dimension_product") == 0) { return call_dimension_product(nrhs, args, fault); }
if (strcmp(name, "dimension_quotient") == 0) { return call_dimension_quotient(nrhs, args, fault); }
if (strcmp(name, "dimension_power") == 0) { return call_dimension_power(nrhs, args, fault); }
if (strcmp(name, "rational_new") == 0) { return call_rational_new(nrhs, args, fault); }
if (strcmp(name, "rational_checked_add") == 0) { return call_rational_checked_add(nrhs, args, fault); }
if (strcmp(name, "rational_checked_sub") == 0) { return call_rational_checked_sub(nrhs, args, fault); }
if (strcmp(name, "rational_checked_mul") == 0) { return call_rational_checked_mul(nrhs, args, fault); }
if (strcmp(name, "rational_checked_div") == 0) { return call_rational_checked_div(nrhs, args, fault); }
if (strcmp(name, "rational_checked_neg") == 0) { return call_rational_checked_neg(nrhs, args, fault); }
if (strcmp(name, "format_dimension") == 0) { return call_format_dimension(nrhs, args, fault); }
if (strcmp(name, "parse_dimension") == 0) { return call_parse_dimension(nrhs, args, fault); }
if (strcmp(name, "find") == 0) { return call_find(nrhs, args, fault); }
if (strcmp(name, "catalog") == 0) { return call_catalog(nrhs, args, fault); }
if (strcmp(name, "archimedes") == 0) { return call_archimedes(nrhs, args, fault); }
if (strcmp(name, "archimedes_f32") == 0) { return call_archimedes_f32(nrhs, args, fault); }
if (strcmp(name, "galilei") == 0) { return call_galilei(nrhs, args, fault); }
if (strcmp(name, "galilei_f32") == 0) { return call_galilei_f32(nrhs, args, fault); }
if (strcmp(name, "morton") == 0) { return call_morton(nrhs, args, fault); }
if (strcmp(name, "morton_f32") == 0) { return call_morton_f32(nrhs, args, fault); }
if (strcmp(name, "ohnesorge") == 0) { return call_ohnesorge(nrhs, args, fault); }
if (strcmp(name, "ohnesorge_f32") == 0) { return call_ohnesorge_f32(nrhs, args, fault); }
if (strcmp(name, "dean") == 0) { return call_dean(nrhs, args, fault); }
if (strcmp(name, "dean_f32") == 0) { return call_dean_f32(nrhs, args, fault); }
if (strcmp(name, "rossby") == 0) { return call_rossby(nrhs, args, fault); }
if (strcmp(name, "rossby_f32") == 0) { return call_rossby_f32(nrhs, args, fault); }
if (strcmp(name, "ekman") == 0) { return call_ekman(nrhs, args, fault); }
if (strcmp(name, "ekman_f32") == 0) { return call_ekman_f32(nrhs, args, fault); }
if (strcmp(name, "cauchy") == 0) { return call_cauchy(nrhs, args, fault); }
if (strcmp(name, "cauchy_f32") == 0) { return call_cauchy_f32(nrhs, args, fault); }
if (strcmp(name, "stokes_number") == 0) { return call_stokes_number(nrhs, args, fault); }
if (strcmp(name, "stokes_number_f32") == 0) { return call_stokes_number_f32(nrhs, args, fault); }
if (strcmp(name, "hartmann") == 0) { return call_hartmann(nrhs, args, fault); }
if (strcmp(name, "hartmann_f32") == 0) { return call_hartmann_f32(nrhs, args, fault); }
if (strcmp(name, "jakob") == 0) { return call_jakob(nrhs, args, fault); }
if (strcmp(name, "jakob_f32") == 0) { return call_jakob_f32(nrhs, args, fault); }
if (strcmp(name, "stefan") == 0) { return call_stefan(nrhs, args, fault); }
if (strcmp(name, "stefan_f32") == 0) { return call_stefan_f32(nrhs, args, fault); }
if (strcmp(name, "graetz") == 0) { return call_graetz(nrhs, args, fault); }
if (strcmp(name, "graetz_f32") == 0) { return call_graetz_f32(nrhs, args, fault); }
if (strcmp(name, "boiling") == 0) { return call_boiling(nrhs, args, fault); }
if (strcmp(name, "boiling_f32") == 0) { return call_boiling_f32(nrhs, args, fault); }
if (strcmp(name, "damkohler") == 0) { return call_damkohler(nrhs, args, fault); }
if (strcmp(name, "damkohler_f32") == 0) { return call_damkohler_f32(nrhs, args, fault); }
if (strcmp(name, "thiele_modulus") == 0) { return call_thiele_modulus(nrhs, args, fault); }
if (strcmp(name, "thiele_modulus_f32") == 0) { return call_thiele_modulus_f32(nrhs, args, fault); }
if (strcmp(name, "mass_stanton") == 0) { return call_mass_stanton(nrhs, args, fault); }
if (strcmp(name, "mass_stanton_f32") == 0) { return call_mass_stanton_f32(nrhs, args, fault); }
if (strcmp(name, "mass_biot") == 0) { return call_mass_biot(nrhs, args, fault); }
if (strcmp(name, "mass_biot_f32") == 0) { return call_mass_biot_f32(nrhs, args, fault); }
if (strcmp(name, "repeating_by_preference") == 0) { return call_repeating_by_preference(nrhs, args, fault); }
if (strcmp(name, "is_repeating_set") == 0) { return call_is_repeating_set(nrhs, args, fault); }
if (strcmp(name, "pi_value") == 0) { return call_pi_value(nrhs, args, fault); }
if (strcmp(name, "pi_value_f32") == 0) { return call_pi_value_f32(nrhs, args, fault); }
if (strcmp(name, "prototype_value") == 0) { return call_prototype_value(nrhs, args, fault); }
if (strcmp(name, "prototype_value_f32") == 0) { return call_prototype_value_f32(nrhs, args, fault); }
if (strcmp(name, "catalog_len") == 0) { return call_catalog_len(nrhs, args, fault); }
if (strcmp(name, "reynolds_u") == 0) { return call_reynolds_u(nrhs, args, fault); }
if (strcmp(name, "reynolds_kinematic_u") == 0) { return call_reynolds_kinematic_u(nrhs, args, fault); }
if (strcmp(name, "mach_u") == 0) { return call_mach_u(nrhs, args, fault); }
if (strcmp(name, "froude_u") == 0) { return call_froude_u(nrhs, args, fault); }
if (strcmp(name, "euler_u") == 0) { return call_euler_u(nrhs, args, fault); }
if (strcmp(name, "strouhal_u") == 0) { return call_strouhal_u(nrhs, args, fault); }
if (strcmp(name, "knudsen_u") == 0) { return call_knudsen_u(nrhs, args, fault); }
if (strcmp(name, "weber_u") == 0) { return call_weber_u(nrhs, args, fault); }
if (strcmp(name, "capillary_u") == 0) { return call_capillary_u(nrhs, args, fault); }
if (strcmp(name, "bond_u") == 0) { return call_bond_u(nrhs, args, fault); }
if (strcmp(name, "prandtl_u") == 0) { return call_prandtl_u(nrhs, args, fault); }
if (strcmp(name, "nusselt_u") == 0) { return call_nusselt_u(nrhs, args, fault); }
if (strcmp(name, "biot_u") == 0) { return call_biot_u(nrhs, args, fault); }
if (strcmp(name, "peclet_u") == 0) { return call_peclet_u(nrhs, args, fault); }
if (strcmp(name, "stanton_u") == 0) { return call_stanton_u(nrhs, args, fault); }
if (strcmp(name, "fourier_u") == 0) { return call_fourier_u(nrhs, args, fault); }
if (strcmp(name, "schmidt_u") == 0) { return call_schmidt_u(nrhs, args, fault); }
if (strcmp(name, "sherwood_u") == 0) { return call_sherwood_u(nrhs, args, fault); }
if (strcmp(name, "lewis_u") == 0) { return call_lewis_u(nrhs, args, fault); }
if (strcmp(name, "mass_peclet_u") == 0) { return call_mass_peclet_u(nrhs, args, fault); }
if (strcmp(name, "grashof_u") == 0) { return call_grashof_u(nrhs, args, fault); }
if (strcmp(name, "rayleigh_u") == 0) { return call_rayleigh_u(nrhs, args, fault); }
if (strcmp(name, "richardson_u") == 0) { return call_richardson_u(nrhs, args, fault); }
if (strcmp(name, "eckert_u") == 0) { return call_eckert_u(nrhs, args, fault); }
if (strcmp(name, "archimedes_u") == 0) { return call_archimedes_u(nrhs, args, fault); }
if (strcmp(name, "galilei_u") == 0) { return call_galilei_u(nrhs, args, fault); }
if (strcmp(name, "morton_u") == 0) { return call_morton_u(nrhs, args, fault); }
if (strcmp(name, "ohnesorge_u") == 0) { return call_ohnesorge_u(nrhs, args, fault); }
if (strcmp(name, "dean_u") == 0) { return call_dean_u(nrhs, args, fault); }
if (strcmp(name, "rossby_u") == 0) { return call_rossby_u(nrhs, args, fault); }
if (strcmp(name, "ekman_u") == 0) { return call_ekman_u(nrhs, args, fault); }
if (strcmp(name, "cauchy_u") == 0) { return call_cauchy_u(nrhs, args, fault); }
if (strcmp(name, "stokes_number_u") == 0) { return call_stokes_number_u(nrhs, args, fault); }
if (strcmp(name, "hartmann_u") == 0) { return call_hartmann_u(nrhs, args, fault); }
if (strcmp(name, "jakob_u") == 0) { return call_jakob_u(nrhs, args, fault); }
if (strcmp(name, "stefan_u") == 0) { return call_stefan_u(nrhs, args, fault); }
if (strcmp(name, "graetz_u") == 0) { return call_graetz_u(nrhs, args, fault); }
if (strcmp(name, "boiling_u") == 0) { return call_boiling_u(nrhs, args, fault); }
if (strcmp(name, "damkohler_u") == 0) { return call_damkohler_u(nrhs, args, fault); }
if (strcmp(name, "thiele_modulus_u") == 0) { return call_thiele_modulus_u(nrhs, args, fault); }
if (strcmp(name, "mass_stanton_u") == 0) { return call_mass_stanton_u(nrhs, args, fault); }
if (strcmp(name, "mass_biot_u") == 0) { return call_mass_biot_u(nrhs, args, fault); }
mexErrMsgIdAndTxt("ricemath:dimensional:invalid_input", "Unknown function: %s", name);
return NULL; }
