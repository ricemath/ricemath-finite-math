package com.ricemath.finitemath;

/** Tells when the payment of each period is made. */
public enum When {
    /** The payment is made at the end of each period. */
    END(0),
    /** The payment is made at the start of each period. */
    BEGIN(1);

    final int value;

    When(int value) {
        this.value = value;
    }
}
