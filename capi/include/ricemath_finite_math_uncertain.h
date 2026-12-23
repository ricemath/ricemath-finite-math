/* Optional C99 header: measured values (a value with a standard deviation).
 * It includes the plain header, which stays unchanged; a client that needs no
 * uncertainty does not include this file.
 * Types (frozen layouts, equal in every ricemath library):
 *   rm_measured         { double value, std_dev; }                 16 bytes
 *   rm_measured_out     { double value, std_dev; int32_t note; }   24 bytes
 *   rm_measured_f32     { float value, std_dev; }                   8 bytes
 *   rm_measured_out_f32 { float value, std_dev; int32_t note; }    12 bytes
 * Each type has its own guard (RM_MEASURED_DEFINED, RM_MEASURED_OUT_DEFINED,
 * RM_MEASURED_F32_DEFINED, RM_MEASURED_OUT_F32_DEFINED), so another ricemath
 * header can define the same type in any include order.
 * note: the caller MUST inspect note after every call with a measured output.
 * 0 is nothing to report. Else note = kind + 256 * (input position + 1);
 * kind alone (no position part) is a seam with no named input.
 * kind 1 (RM_FINITE_NOTE_NEAR_LIMIT): the result is near a limit of the model.
 * kind 2 (RM_FINITE_NOTE_UNAVAILABLE): value and std_dev are NaN.
 * Decode: kind = note & 255, position = (note >> 8) - 1 when note >= 256.
 * A call with a note returns status 0. A call that returns another status
 * leaves the result memory unchanged. std_dev must be finite and not negative;
 * else the status is RM_FINITE_INVALID_STD_DEV with the position of the input.
 * rm_finite_math_note_text returns a static, nul-terminated text; do not free it.
 */
#ifndef RICEMATH_FINITE_MATH_UNCERTAIN_H
#define RICEMATH_FINITE_MATH_UNCERTAIN_H
#include "ricemath_finite_math.h"

#define RM_FINITE_INVALID_STD_DEV 16
#define RM_FINITE_NOTE_NEAR_LIMIT 1
#define RM_FINITE_NOTE_UNAVAILABLE 2

#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif

#ifdef __cplusplus
extern "C" {
#endif

const char *rm_finite_math_note_text(int32_t note);

#ifdef __cplusplus
}
#endif
#endif
