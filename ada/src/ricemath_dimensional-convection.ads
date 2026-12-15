--  Named convection numbers. Arithmetic follows src/convection.rs.

generic
   type Real is digits <>;
package Ricemath_Dimensional.Convection with
    SPARK_Mode => Off  --  float arithmetic
is
   type Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Fault : Error;
      end case;
   end record;

   --  Gr = g beta dt l**3 / nu**2, dimensionless.
   --  SI: g m/s**2, beta 1/K, dt K, l m, nu m**2/s.
   --  Invalid_Input: first nonfinite input or nonpositive g, l, nu.
   --  No_Value: result overflow. Signed beta and dt are valid.
   function Grashof (G, Beta, Dt, L, Nu : Real) return Result;

   --  Ra = g beta dt l**3 / (nu alpha), dimensionless.
   --  SI: as Grashof; alpha m**2/s.
   --  Invalid_Input: first nonfinite input or nonpositive g, l, nu, alpha.
   --  No_Value: result overflow. Signed beta and dt are valid.
   function Rayleigh (G, Beta, Dt, L, Nu, Alpha : Real) return Result;

   --  Ri = g beta dt l / v**2, dimensionless.
   --  SI: g m/s**2, beta 1/K, dt K, l m, v m/s.
   --  Invalid_Input: first nonfinite input or nonpositive g, l, v.
   --  No_Value: result overflow. Signed beta and dt are valid.
   function Richardson (G, Beta, Dt, L, V : Real) return Result;

   --  Ec = v**2 / (cp dt), dimensionless.
   --  SI: v m/s, cp J/(kg K), dt K (a difference).
   --  Invalid_Input: first nonfinite input, v < 0, cp <= 0 or dt = 0.
   --  No_Value: result overflow. Signed nonzero dt is valid.
   function Eckert (V, Cp, Dt : Real) return Result;
end Ricemath_Dimensional.Convection;
