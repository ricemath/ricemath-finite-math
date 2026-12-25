package com.ricemath.finitemath;

/** Result types and codes for the bond and day count methods of {@link FiniteMath}. */
public final class Bonds {
    private Bonds() {
    }

    /** A day count convention; the codes are those of the C library. */
    public enum Convention {
        /** 30/360 bond basis. */
        THIRTY_360_BOND_BASIS(0),
        /** 30E/360. */
        THIRTY_360_EUROPEAN(1),
        /** Actual/360. */
        ACTUAL_360(2),
        /** Actual/365 fixed. */
        ACTUAL_365_FIXED(3),
        /** Actual/364. */
        ACTUAL_364(4),
        /** Actual/Actual ISDA. */
        ACTUAL_ACTUAL_ISDA(5),
        /** Actual/Actual ICMA; needs the next coupon date and the frequency. */
        ACTUAL_ACTUAL_ICMA(6);

        private final int code;

        Convention(int code) {
            this.code = code;
        }

        /**
         * Returns the code of the C library.
         *
         * @return the code, 0 to 6
         */
        public int code() {
            return code;
        }
    }

    /**
     * Dirty price, accrued interest and clean price.
     *
     * @param dirty the dirty price
     * @param accrued the accrued interest
     * @param clean the clean price
     */
    public record Price(double dirty, double accrued, double clean) {
    }

    /**
     * Dirty price, accrued interest and clean price in single precision.
     *
     * @param dirty the dirty price
     * @param accrued the accrued interest
     * @param clean the clean price
     */
    public record PriceF32(float dirty, float accrued, float clean) {
    }

    /**
     * Duration measures of a bond.
     *
     * @param macaulay the Macaulay duration in years
     * @param modified the modified duration
     * @param convexity the convexity
     * @param priceChange1Bp the first-order price change for a rise of one basis point
     */
    public record Duration(double macaulay, double modified, double convexity, double priceChange1Bp) {
    }

    /**
     * Duration measures of a bond in single precision.
     *
     * @param macaulay the Macaulay duration in years
     * @param modified the modified duration
     * @param convexity the convexity
     * @param priceChange1Bp the first-order price change for a rise of one basis point
     */
    public record DurationF32(float macaulay, float modified, float convexity, float priceChange1Bp) {
    }

    /**
     * A day count factor: the exact fraction and its value.
     *
     * @param numerator the numerator
     * @param denominator the denominator
     * @param factor the value
     */
    public record DayCount(long numerator, long denominator, double factor) {
    }

    /**
     * A day count factor in single precision.
     *
     * @param numerator the numerator
     * @param denominator the denominator
     * @param factor the value
     */
    public record DayCountF32(long numerator, long denominator, float factor) {
    }
}
