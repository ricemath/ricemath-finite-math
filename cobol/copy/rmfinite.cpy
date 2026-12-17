      *> Constants and records of capi/include/ricemath_finite_math.h.
      *> Status kinds: the kind of an error code is code mod 256.
       78 RM-FINITE-OK              VALUE 0.
       78 RM-FINITE-INVALID-INPUT   VALUE 1.
       78 RM-FINITE-LENGTH-MISMATCH VALUE 2.
       78 RM-FINITE-SINGULAR        VALUE 3.
       78 RM-FINITE-NO-VALUE        VALUE 4.
       78 RM-FINITE-NO-SOLUTION     VALUE 5.
       78 RM-FINITE-NULL-POINTER    VALUE 6.
       78 RM-FINITE-PANIC           VALUE 7.
       78 RM-FINITE-UNKNOWN-ERROR   VALUE 8.
      *> The when argument of the time value functions.
       78 RM-FINITE-WHEN-END        VALUE 0.
       78 RM-FINITE-WHEN-BEGIN      VALUE 1.
      *> Bits of RM-DETAIL-SET.
       78 RM-FINITE-DETAIL-EXPECTED       VALUE 1.
       78 RM-FINITE-DETAIL-FOUND          VALUE 2.
       78 RM-FINITE-DETAIL-INDEX          VALUE 4.
       78 RM-FINITE-DETAIL-EXPECTED-VALUE VALUE 8.
       78 RM-FINITE-DETAIL-FOUND-VALUE    VALUE 16.
      *> rm_finite_error_detail: 208 bytes, no padding.
       01 RM-DETAIL.
          05 RM-DETAIL-CODE           PIC S9(9) COMP-5.
          05 RM-DETAIL-SET            PIC 9(9) COMP-5.
          05 RM-DETAIL-EXPECTED       PIC 9(18) COMP-5.
          05 RM-DETAIL-FOUND          PIC 9(18) COMP-5.
          05 RM-DETAIL-INDEX          PIC 9(18) COMP-5.
          05 RM-DETAIL-EXPECTED-VALUE COMP-2.
          05 RM-DETAIL-FOUND-VALUE    COMP-2.
          05 RM-DETAIL-FIELD          PIC X(32).
          05 RM-DETAIL-REASON         PIC X(128).
