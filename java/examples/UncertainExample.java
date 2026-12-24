import com.ricemath.dimensional.Dimensional;
import com.ricemath.dimensional.Measured;
import com.ricemath.dimensional.UncertainResult;

/** Shows a plain call and the corresponding call with a measured input. */
public final class UncertainExample {
  private UncertainExample() {}

  /**
   * Runs the example.
   *
   * @param args not used
   */
  public static void main(String[] args) {
    double plain = Dimensional.reynolds(998.2, 1.5, 0.05, 0.001002);
    UncertainResult measured =
        Dimensional.reynolds(
            Measured.exact(998.2),
            new Measured(1.5, 0.03),
            Measured.exact(0.05),
            Measured.exact(0.001002));
    System.out.println("plain: " + plain);
    System.out.println("measured value: " + measured.value());
    System.out.println("measured stdDev: " + measured.stdDev());
  }
}
