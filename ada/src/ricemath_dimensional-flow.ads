with Ricemath_Dimensional.Scaled;

generic
   type Real is digits <>;
package Ricemath_Dimensional.Flow with SPARK_Mode => Off  --  float arithmetic
is
   package Arithmetic is new Ricemath_Dimensional.Scaled (Real);
   subtype Result is Arithmetic.Result;
   --  Use coherent units. Each result is dimensionless.
   --  All functions check inputs in signature order before arithmetic.
   --  Invalid_Input gives the first invalid name and its rule text.
   --  No_Value means result overflow in Real. No unit conversion occurs.
   --  Reynolds = (rho * v * l) / (mu).
   --  SI: rho kg/m**3, v m/s, l m, mu Pa s.
   --  Rules: rho P, v N, l P, mu P.
   --  P finite > 0; N finite >= 0; F finite, with either sign.
   function Reynolds (Rho, V, L, Mu : Real) return Result;
   --  Reynolds_Kinematic = (v * l) / (nu).
   --  SI: v m/s, l m, nu m**2/s.
   --  Rules: v N, l P, nu P.
   --  P finite > 0; N finite >= 0; F finite, with either sign.
   function Reynolds_Kinematic (V, L, Nu : Real) return Result;
   --  Mach = (v) / (c).
   --  SI: v and c m/s.
   --  Rules: v N, c P.
   --  P finite > 0; N finite >= 0; F finite, with either sign.
   function Mach (V, C : Real) return Result;
   --  Froude = sqrt((v * v) / (g * l)).
   --  SI: v m/s, g m/s**2, l m.
   --  Rules: v N, g P, l P.
   --  P finite > 0; N finite >= 0; F finite, with either sign.
   function Froude (V, G, L : Real) return Result;
   --  Euler = (dp) / (rho * v * v).
   --  SI: dp Pa, rho kg/m**3, v m/s.
   --  Rules: dp F, rho P, v P.
   --  P finite > 0; N finite >= 0; F finite, with either sign.
   function Euler (Dp, Rho, V : Real) return Result;
end Ricemath_Dimensional.Flow;
