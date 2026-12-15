with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Dimensional.Convection
  with SPARK_Mode => Off  --  float arithmetic
is
   package Elementary is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Finite is new Is_Finite (Real);
   function "+" (S : String) return Text renames To_Text;
   function Compute
     (A, Num, Den  : Values;
      Labels       : Names;
      R            : Rules;
      Root         : Boolean := False;
      Nonzero_Last : Boolean := False) return Result
   is
      M       : Real := 1.0;
      E       : Integer := 0;
      Reasons : constant array (Rule) of Text :=
        [+"must be finite and greater than 0",
         +"must be finite and not negative",
         +"must be finite"];

   begin
      for I in A'Range loop
         if not Finite (A (I))
           or else (R (I) = P and then A (I) <= 0.0)
           or else (R (I) = N and then A (I) < 0.0)
         then
            return
              (False, Invalid (Image (Labels (I)), Image (Reasons (R (I)))));
         end if;
      end loop;
      if Nonzero_Last and then abs A (A'Last) <= 0.0 then
         return (False, Invalid ("dt", "must not be 0"));
      end if;
      --  Mantissa arithmetic and factor order match src/scaled.rs.
      for X of Num loop
         M := M * Real'Fraction (X);
         E := E + Real'Exponent (X) + Real'Exponent (M);
         M := Real'Fraction (M);
      end loop;
      for X of Den loop
         M := M / Real'Fraction (X);
         E := E + Real'Exponent (M) - Real'Exponent (X);
         M := Real'Fraction (M);
      end loop;
      if Root then
         if E mod 2 /= 0 then
            M := M * 2.0;
            E := E - 1;
         end if;
         M := Elementary.Sqrt (M);
         E := E / 2;
      end if;
      if M = 0.0 or else E <= Real'Machine_Emax then
         M := Real'Scaling (M, E);
         if Finite (M) then
            return (True, M);
         end if;
      end if;
      return
        (False,
         No_Value_Error ("the result is not a finite value of the type"));
   end Compute;
   function Grashof (G, Beta, Dt, L, Nu : Real) return Result
   is (Compute
         ([G, Beta, Dt, L, Nu],
          [G, Beta, Dt, L, L, L],
          [Nu, Nu],
          [+"g", +"beta", +"dt", +"l", +"nu"],
          [P, F, F, P, P]));
   function Rayleigh (G, Beta, Dt, L, Nu, Alpha : Real) return Result
   is (Compute
         ([G, Beta, Dt, L, Nu, Alpha],
          [G, Beta, Dt, L, L, L],
          [Nu, Alpha],
          [+"g", +"beta", +"dt", +"l", +"nu", +"alpha"],
          [P, F, F, P, P, P]));
   function Richardson (G, Beta, Dt, L, V : Real) return Result
   is (Compute
         ([G, Beta, Dt, L, V],
          [G, Beta, Dt, L],
          [V, V],
          [+"g", +"beta", +"dt", +"l", +"v"],
          [P, F, F, P, P]));
   function Eckert (V, Cp, Dt : Real) return Result
   is (Compute
         ([V, Cp, Dt],
          [V, V],
          [Cp, Dt],
          [+"v", +"cp", +"dt"],
          [N, P, F],
          Nonzero_Last => True));
end Ricemath_Dimensional.Convection;
