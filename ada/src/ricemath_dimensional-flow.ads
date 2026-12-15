with Ricemath_Dimensional.Scaled;

generic
   type Real is digits <>;
package Ricemath_Dimensional.Flow with SPARK_Mode => Off  --  float arithmetic
is
   package Arithmetic is new Ricemath_Dimensional.Scaled (Real);
   subtype Result is Arithmetic.Result;
   use Arithmetic;
   function "+" (S : String) return Text renames To_Text;
   function "+" (X : Real) return Values
   is ([X]);
   --  Dimensionless results in coherent SI units. Inputs are checked in order.
   --  Invalid_Input: first failed P (> 0), N (>= 0), or F (any sign) rule.
   --  Each rule requires finite input.
   --  No_Value: result overflow. The rule arrays below follow argument order.
   --  Reynolds = (rho * v * l) / (mu).
   --  SI: rho kg/m**3, v m/s, l m, mu Pa s.
   function Reynolds (Rho, V, L, Mu : Real) return Result
   is (Compute
         ([Rho, V, L, Mu],
          [Rho, V, L],
          +Mu,
          [+"rho", +"v", +"l", +"mu"],
          [P, N, P, P]));
   --  Reynolds_Kinematic = (v * l) / (nu).
   --  SI: v m/s, l m, nu m**2/s.
   function Reynolds_Kinematic (V, L, Nu : Real) return Result
   is (Compute ([V, L, Nu], [V, L], +Nu, [+"v", +"l", +"nu"], [N, P, P]));
   --  Mach = (v) / (c).
   --  SI: v and c m/s.
   function Mach (V, C : Real) return Result
   is (Compute ([V, C], +V, +C, [+"v", +"c"], [N, P]));
   --  Froude = sqrt((v * v) / (g * l)).
   --  SI: v m/s, g m/s**2, l m.
   function Froude (V, G, L : Real) return Result
   is (Compute
         ([V, G, L], [V, V], [G, L], [+"v", +"g", +"l"], [N, P, P], True));
   --  Euler = (dp) / (rho * v * v).
   --  SI: dp Pa, rho kg/m**3, v m/s.
   function Euler (Dp, Rho, V : Real) return Result
   is (Compute
         ([Dp, Rho, V], +Dp, [Rho, V, V], [+"dp", +"rho", +"v"], [F, P, P]));
end Ricemath_Dimensional.Flow;
