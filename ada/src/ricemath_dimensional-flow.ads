with Ricemath_Dimensional.Scaled;

generic
   type Real is digits <>;
package Ricemath_Dimensional.Flow with SPARK_Mode => Off  --  float arithmetic
is
   package Arithmetic is new Ricemath_Dimensional.Scaled (Real);
   subtype Result is Arithmetic.Result;
   use Arithmetic;
   function "+" (S : String) return Text renames To_Text;
   --  Coherent SI units; dimensionless results. P: finite > 0; N: finite
   -- >= 0;
   --  F: finite, either sign. No_Value means result overflow in Real.
   --  All functions check inputs in signature order before arithmetic.
   --  Invalid_Input gives the first invalid name and its rule text.
   --  Reynolds = (rho * v * l) / (mu).
   --  SI: rho kg/m**3, v m/s, l m, mu Pa s. Rules: rho P, v N, l P, mu
   -- P.
   function Reynolds (Rho, V, L, Mu : Real) return Result
   is (Compute
         ([Rho, V, L, Mu],
          [Rho, V, L],
          Values'([Mu]),
          [+"rho", +"v", +"l", +"mu"],
          [P, N, P, P]));
   --  Reynolds_Kinematic = (v * l) / (nu).
   --  SI: v m/s, l m, nu m**2/s. Rules: v N, l P, nu P.
   function Reynolds_Kinematic (V, L, Nu : Real) return Result
   is (Compute
         ([V, L, Nu], [V, L], Values'([Nu]), [+"v", +"l", +"nu"], [N, P, P]));
   --  Mach = (v) / (c).
   --  SI: v and c m/s. Rules: v N, c P.
   function Mach (V, C : Real) return Result
   is (Compute ([V, C], Values'([V]), Values'([C]), [+"v", +"c"], [N, P]));
   --  Froude = sqrt((v * v) / (g * l)).
   --  SI: v m/s, g m/s**2, l m. Rules: v N, g P, l P.
   function Froude (V, G, L : Real) return Result
   is (Compute
         ([V, G, L], [V, V], [G, L], [+"v", +"g", +"l"], [N, P, P], True));
   --  Euler = (dp) / (rho * v * v).
   --  SI: dp Pa, rho kg/m**3, v m/s. Rules: dp F, rho P, v P.
   function Euler (Dp, Rho, V : Real) return Result
   is (Compute
         ([Dp, Rho, V],
          Values'([Dp]),
          [Rho, V, V],
          [+"dp", +"rho", +"v"],
          [F, P, P]));
end Ricemath_Dimensional.Flow;
