#include "other_lib.h"
#include "ricemath_dimensional_uncertain.h"

rm_measured_out other_scale(rm_measured in, double k)
{
    rm_measured_out out;
    out.value = in.value * k;
    out.std_dev = in.std_dev * k;
    out.note = RM_DIMENSIONAL_NOTE_NEAR_LIMIT + 256 * 3;
    return out;
}
