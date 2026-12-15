package body Ricemath_Dimensional.Convection
  with SPARK_Mode => Off  --  float arithmetic
is
   function Finite is new Is_Finite (Real);
   function "+" (S : String) return Text renames To_Text;
   type Values is array (Positive range <>) of Real;
   type Rule is (P, N, F);
   type Rules is array (Positive range <>) of Rule;
   type Names is array (Positive range <>) of Text;
   function Ratio (Num, Den : Values) return Result;
   function Compute
     (A          : Values;
      N          : Names;
      R          : Rules;
      Num, Den   : Values;
      Nonzero_Dt : Boolean := False) return Result;
   --  Mantissa arithmetic and factor order match src/scaled.rs.
   function Ratio (Num, Den : Values) return Result is
      M     : Real := 1.0;
      E     : Integer := 0;
      F     : Real;
      Shift : Integer;
   begin
      for X of Num loop
         F := Real'Fraction (X);
         Shift := Real'Exponent (X);
         M := M * F;
         E := E + Shift + Real'Exponent (M);
         M := Real'Fraction (M);
      end loop;
      for X of Den loop
         F := Real'Fraction (X);
         Shift := Real'Exponent (X);
         M := M / F;
         E := E + Real'Exponent (M) - Shift;
         M := Real'Fraction (M);
      end loop;
      --  Scaling an overflowing value can raise Constraint_Error in Ada.
      if M /= 0.0 and then E > Real'Machine_Emax then
         return
           (False,
            No_Value_Error ("the result is not a finite value of the type"));
      end if;
      M := Real'Scaling (M, E);
      if not Finite (M) then
         return
           (False,
            No_Value_Error ("the result is not a finite value of the type"));
      end if;
      return (True, M);
   end Ratio;
   function Compute
     (A          : Values;
      N          : Names;
      R          : Rules;
      Num, Den   : Values;
      Nonzero_Dt : Boolean := False) return Result
   is
      Reason : Text;
      Good   : Boolean;
   begin
      for I in A'Range loop
         Good := Finite (A (I));
         case R (I) is
            when P =>
               Good := Good and then A (I) > 0.0;
               Reason := +"must be finite and greater than 0";

            when N =>
               Good := Good and then A (I) >= 0.0;
               Reason := +"must be finite and not negative";

            when F =>
               Reason := +"must be finite";
         end case;
         if not Good then
            return (False, Invalid (Image (N (I)), Image (Reason)));
         end if;
      end loop;
      if Nonzero_Dt and then abs A (3) <= 0.0 then
         return (False, Invalid ("dt", "must not be 0"));
      end if;
      return Ratio (Num, Den);
   end Compute;
   function Grashof (G, Beta, Dt, L, Nu : Real) return Result
   is (Compute
         ([G, Beta, Dt, L, Nu],
          [+"g", +"beta", +"dt", +"l", +"nu"],
          [P, F, F, P, P],
          [G, Beta, Dt, L, L, L],
          [Nu, Nu]));
   function Rayleigh (G, Beta, Dt, L, Nu, Alpha : Real) return Result
   is (Compute
         ([G, Beta, Dt, L, Nu, Alpha],
          [+"g", +"beta", +"dt", +"l", +"nu", +"alpha"],
          [P, F, F, P, P, P],
          [G, Beta, Dt, L, L, L],
          [Nu, Alpha]));
   function Richardson (G, Beta, Dt, L, V : Real) return Result
   is (Compute
         ([G, Beta, Dt, L, V],
          [+"g", +"beta", +"dt", +"l", +"v"],
          [P, F, F, P, P],
          [G, Beta, Dt, L],
          [V, V]));
   function Eckert (V, Cp, Dt : Real) return Result
   is (Compute
         ([V, Cp, Dt],
          [+"v", +"cp", +"dt"],
          [N, P, F],
          [V, V],
          [Cp, Dt],
          Nonzero_Dt => True));
end Ricemath_Dimensional.Convection;
