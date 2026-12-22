package com.ricemath.finitemath;

import java.util.concurrent.atomic.AtomicInteger;

/** Calls the methods from 4 threads at the same time and compares with the result of one thread. */
public final class ThreadTest {
    private ThreadTest() {
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws InterruptedException when a thread is interrupted
     */
    public static void main(String[] args) throws InterruptedException {
        double[] a = {4, 3, 6, 3};
        double[] b = {1, -2, 0.5, 7};
        double[] expectedProduct = FiniteMath.multiply(2, 2, 2, a, b);
        double expectedFv = FiniteMath.fv(0.01, 24, -100, 0, When.END);
        Period[] expectedTable = FiniteMath.schedule(0.005, 36, 10000.0);
        AtomicInteger bad = new AtomicInteger();
        Thread[] threads = new Thread[4];
        for (int t = 0; t < threads.length; t++) {
            threads[t] = new Thread(() -> {
                for (int i = 0; i < 2000; i++) {
                    if (FiniteMath.fv(0.01, 24, -100, 0, When.END) != expectedFv) {
                        bad.incrementAndGet();
                    }
                    if (!java.util.Arrays.equals(FiniteMath.multiply(2, 2, 2, a, b), expectedProduct)) {
                        bad.incrementAndGet();
                    }
                    if (i % 50 == 0 && !java.util.Arrays.equals(FiniteMath.schedule(0.005, 36, 10000.0), expectedTable)) {
                        bad.incrementAndGet();
                    }
                    try {
                        FiniteMath.fv(-1.0, 1, 1, 1, When.END);
                        bad.incrementAndGet();
                    } catch (FiniteMathException e) {
                        if (e.kind() != ErrorKind.INVALID_INPUT) {
                            bad.incrementAndGet();
                        }
                    }
                }
            });
            threads[t].start();
        }
        for (Thread thread : threads) {
            thread.join();
        }
        if (bad.get() != 0) {
            System.out.println("FAILED: " + bad.get() + " wrong results from 4 threads");
            System.exit(1);
        }
        System.out.println("ThreadTest ok");
    }
}
