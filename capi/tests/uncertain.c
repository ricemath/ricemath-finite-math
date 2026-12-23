/* C99 check of the optional uncertainty header: layouts, guards, notes, text. */
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_finite_math_uncertain.h"
/* A second header that defines the same guarded types (as another library does). */
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif

static int failures;
static void check_at(int ok, int line) {
    if (!ok) {
        printf("FAIL line %d\n", line);
        failures++;
    }
}
#define CHECK(c) check_at((c) ? 1 : 0, __LINE__)

static void check_layouts(void) {
    rm_measured_out o = { 2.0, 0.5, 257 };
    rm_measured_out_f32 of = { 1.0f, 0.5f, 2 };
    CHECK(sizeof(rm_measured) == 16 && offsetof(rm_measured, std_dev) == 8);
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, std_dev) == 8 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4);
    CHECK(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8);
    CHECK(o.note == 257 && of.note == 2);
    CHECK(RM_FINITE_INVALID_STD_DEV > RM_FINITE_UNKNOWN_ERROR);
}

/* note = kind + 256 * (zero-based position + 1) */
static void check_one_kind(int32_t kind) {
    int32_t position;
    for (position = 0; position < 5; position++) {
        int32_t n = kind + 256 * (position + 1);
        CHECK((n & 255) == kind && (n >> 8) - 1 == position);
        CHECK(strcmp(rm_finite_math_note_text(n), rm_finite_math_note_text(kind)) == 0);
    }
}

static void check_texts(void) {
    check_one_kind(1);
    check_one_kind(2);
    CHECK(strcmp(rm_finite_math_note_text(0), "no note") == 0);
    CHECK(strcmp(rm_finite_math_note_text(RM_FINITE_NOTE_NEAR_LIMIT), "near_limit") == 0);
    CHECK(strcmp(rm_finite_math_note_text(RM_FINITE_NOTE_UNAVAILABLE + 512), "unavailable") == 0);
    CHECK(rm_finite_math_note_text(1) == rm_finite_math_note_text(1));
}

int main(void) {
    check_layouts();
    check_texts();
    if (failures == 0) {
        printf("uncertain header: ok\n");
    }
    return failures != 0;
}
