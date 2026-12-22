import com.ricemath.dimensional.Dimensional;
import com.ricemath.dimensional.DimensionalException;

/** Computes one Reynolds number and shows how an error looks. */
public final class Example {
  private Example() {}

  /**
   * Runs the example.
   *
   * @param args not used
   */
  public static void main(String[] args) {
    double re = Dimensional.reynolds(998.2, 1.5, 0.05, 0.001002);
    System.out.println("Reynolds number: " + re);
    try {
      Dimensional.reynolds(-1.0, 1.5, 0.05, 0.001002);
    } catch (DimensionalException e) {
      System.out.println("kind: " + e.kind());
      System.out.println("field: " + e.field());
      System.out.println("reason: " + e.reason());
    }
  }
}
