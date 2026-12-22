package com.ricemath.dimensional;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicReference;

/** Given 4 threads, when each calls the library many times, then every result is right. */
public final class ThreadTest {
  private ThreadTest() {}

  /**
   * Runs the checks.
   *
   * @param args not used
   * @throws InterruptedException when a thread is interrupted
   */
  public static void main(String[] args) throws InterruptedException {
    double expected = Dimensional.reynolds(998.2, 1.5, 0.05, 0.001002);
    Dimension[] vars = {
      Dimension.of(1, -3, 0, 0, 0, 0, 0), Dimension.of(0, 1, -1, 0, 0, 0, 0), Dimension.of(0, 1, 0, 0, 0, 0, 0)
    };
    AtomicReference<Throwable> failure = new AtomicReference<>();
    List<Thread> threads = new ArrayList<>();
    for (int t = 0; t < 4; t++) {
      Thread thread =
          new Thread(
              () -> {
                try {
                  for (int i = 0; i < 2000; i++) {
                    Check.that(Dimensional.reynolds(998.2, 1.5, 0.05, 0.001002) == expected, "reynolds");
                    Check.equal(3, Dimensional.rank(vars), "rank");
                    try {
                      Dimensional.reynolds(-1.0, 1.5, 0.05, 0.001002);
                      Check.that(false, "must throw");
                    } catch (DimensionalException e) {
                      Check.equal("rho", e.field(), "field");
                    }
                  }
                } catch (Throwable e) {
                  failure.compareAndSet(null, e);
                }
              });
      threads.add(thread);
      thread.start();
    }
    for (Thread thread : threads) {
      thread.join();
    }
    if (failure.get() != null) {
      throw new AssertionError("a thread failed", failure.get());
    }
    System.out.println("ThreadTest: 4 threads passed");
  }
}
