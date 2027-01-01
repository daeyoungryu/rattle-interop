import dev.rattleinterop.PSquare11;
public final class Smoke {
    public static void main(String[] args) {
        double[] values = {2,9,3,7,6,7,8,9,11,10,14};
        if (PSquare11.estimate(values,50) != 7.6875) throw new AssertionError();
        if (PSquare11.estimateOnce(values,50) != 8.577835648148149) throw new AssertionError();
        if (!Double.isNaN(PSquare11.estimate(new double[0],50))) throw new AssertionError();
        for (double[] invalid : new double[][] { null, {Double.NaN}, new double[1000001] }) {
            try { PSquare11.estimateOnce(invalid, 50); throw new AssertionError(); }
            catch (IllegalArgumentException expected) { }
            try { PSquare11.estimate(invalid, 50); throw new AssertionError(); }
            catch (IllegalArgumentException expected) { }
        }
        System.out.println("Java passed");
    }
}
