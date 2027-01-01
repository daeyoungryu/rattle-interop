package dev.corebridge;

/** UTF-16 code-unit scores. No automatic normalization, encoding or I/O. */
public final class TextScores {
    private TextScores() {}
    public static final int EDIT = 0, LCS = 1, LCS_DISTANCE = 2;
    public static final int LIMIT = 8192;
    public enum Engine { RUST, RATTLE_PROCESS }
    private static final class Native {
        static final boolean READY = load();
        private static boolean load() {
            try {
                System.loadLibrary("textcores_jni");
                return score(EDIT, "", "") == 0;
            } catch (UnsatisfiedLinkError missing) { return false; }
        }
        static native int score(int operation, String left, String right);
    }
    public static boolean available() { return Native.READY; }
    public static int score(int kind, String left, String right, Engine engine) {
        if (left == null || right == null || kind < 0 || kind > 2 || engine == null) {
            throw new IllegalArgumentException("Expected an operation, two strings and an engine");
        }
        if (left.length() > LIMIT || right.length() > LIMIT) {
            throw new IllegalArgumentException("Maximum length is 8192 UTF-16 units per input");
        }
        if (!available()) throw new IllegalStateException("Native text score library unavailable");
        int answer = Native.score(kind | (engine == Engine.RUST ? 0 : 16), left, right);
        if (answer < 0) throw new IllegalStateException("Text score status " + answer);
        return answer;
    }
}
