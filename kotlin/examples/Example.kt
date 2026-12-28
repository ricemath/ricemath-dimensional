import com.ricemath.dimensional.kotlin.DimensionalException
import com.ricemath.dimensional.kotlin.measured
import com.ricemath.dimensional.kotlin.reynolds

/** Computes one Reynolds number, shows an error, then uses a measured input. */
fun main() {
    val re = reynolds(rho = 998.2, v = 1.5, l = 0.05, mu = 0.001002)
    println("Reynolds number: $re")
    try {
        reynolds(rho = -1.0, v = 1.5, l = 0.05, mu = 0.001002)
    } catch (e: DimensionalException) {
        println("kind: ${e.kind()}")
        println("field: ${e.field()}")
        println("reason: ${e.reason()}")
    }
    val result = reynolds(measured(998.2), measured(1.5, stdDev = 0.03), measured(0.05), measured(0.001002))
    println("value: ${result.value}")
    println("stdDev: ${result.stdDev}")
    println("notes: ${result.warnings}")
}
