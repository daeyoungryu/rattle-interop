// SPDX-License-Identifier: MIT
package org.rattle.visvalingamwyatt;
import static java.nio.charset.StandardCharsets.UTF_8;
import java.util.Objects;

/** Load the package's native library from a trusted java.library.path. */
public final class RattleVisvalingamwyatt {
    private RattleVisvalingamwyatt() {}
    static { System.loadLibrary("rattle_visvalingamwyatt"); }
    private static native byte[] invoke0(int mode, byte[] bytes);
    public static byte[] call(byte[] input) {
        return invoke0(0, Objects.requireNonNull(input));
    }
    public static String json(String request) {
        if (!UTF_8.newEncoder().canEncode(request)) throw new IllegalArgumentException("Unpaired surrogate");
        return new String(invoke0(1, request.getBytes(UTF_8)), UTF_8);
    }
}
