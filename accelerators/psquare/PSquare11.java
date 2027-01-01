// SPDX-License-Identifier: MIT
package dev.rattleinterop;
public final class PSquare11 {
    static { System.loadLibrary("psquare11jni"); }
    private PSquare11() {}
    /** Fresh stream with v1.1 semantics. Returns NaN for fewer than three observations. */
    public static native double estimate(double[] values, double percentile);
    /** Use the initialization convention at revision 8424770. */
    public static native double estimateOnce(double[] values, double percentile);
}
