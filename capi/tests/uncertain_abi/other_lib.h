/* A second library that declares the same guarded measured types. */
#ifndef OTHER_LIB_H
#define OTHER_LIB_H
#include <stdint.h>
#ifndef RM_MEASURED_TYPES_DEFINED
#define RM_MEASURED_TYPES_DEFINED
typedef struct rm_measured { double value; double std_dev; } rm_measured;
typedef struct rm_measured_out { double value; double std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_TYPES_DEFINED
#define RM_MEASURED_F32_TYPES_DEFINED
typedef struct rm_measured_f32 { float value; float std_dev; } rm_measured_f32;
typedef struct rm_measured_out_f32 { float value; float std_dev; int32_t note; } rm_measured_out_f32;
#endif
#ifdef __cplusplus
extern "C" {
#endif
rm_measured_out other_scale(rm_measured in, double k);
#ifdef __cplusplus
}
#endif
#endif
