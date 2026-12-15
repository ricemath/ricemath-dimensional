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
   type Values is array (Positive range <>) of Real;
   type Rule is (P, N, F);
   type Rules is array (Positive range <>) of Rule;
   type Names is array (Positive range <>) of Text;
   --  Check A in signature order, then prod(Num)/prod(Den), optionally rooted.
   --  P: finite > 0; N: finite >= 0; F: finite. Invalid_Input names the
   --  first invalid input. No_Value means that the result is not finite.
   function Compute
     (A, Num, Den  : Values;
      Labels       : Names;
      R            : Rules;
      Root         : Boolean := False;
      Nonzero_Last : Boolean := False) return Result;
   --  All results are dimensionless; No_Value means result overflow.
   --  Signed beta and dt are valid.
   --  Gr = g beta dt l**3 / nu**2; g m/s**2, beta 1/K, dt K,
   --  l m, nu m**2/s.
   --  Invalid_Input: first nonfinite input or nonpositive g, l, nu.
   function Grashof (G, Beta, Dt, L, Nu : Real) return Result;
   --  Ra = g beta dt l**3 / (nu alpha); units as Grashof, alpha m**2/s.
   --  Invalid_Input: first nonfinite input or nonpositive g, l, nu, alpha.
   function Rayleigh (G, Beta, Dt, L, Nu, Alpha : Real) return Result;
   --  Ri = g beta dt l / v**2; SI: g m/s**2, beta 1/K, dt K, l m, v m/s.
   --  Invalid_Input: first nonfinite input or nonpositive g, l, v.
   function Richardson (G, Beta, Dt, L, V : Real) return Result;
   --  Ec = v**2 / (cp dt); SI: v m/s, cp J/(kg K), dt K (a difference).
   --  Invalid_Input: first nonfinite input, v < 0, cp <= 0 or dt = 0.
   --  No_Value: result overflow. Signed nonzero dt is valid.
   function Eckert (V, Cp, Dt : Real) return Result;
end Ricemath_Dimensional.Convection;
