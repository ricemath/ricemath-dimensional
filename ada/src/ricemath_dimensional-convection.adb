with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Dimensional.Convection
  with SPARK_Mode => Off  --  float arithmetic
is
   package Elementary is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Finite is new Is_Finite (Real);
   function "+" (S : String) return Text renames To_Text;
   function Compute
     (A, Num, Den        : Values;
      Labels             : Names;
      R                  : Rules;
      Root, Nonzero_Last : Boolean := False) return Result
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

   subtype Wide is Long_Long_Float;
   package Wide_Elementary is new
     Ada.Numerics.Generic_Elementary_Functions (Wide);
   function Wide_Finite is new Is_Finite (Wide);

   function Independent return Correlation_Matrix is
      M : Correlation_Matrix := [others => [others => 0.0]];
   begin
      for I in 1 .. Max_Inputs loop
         M (I, I) := 1.0;
      end loop;
      return M;
   end Independent;

   function Image (N : Note) return String
   is (case N.Kind is
         when No_Note    => "none",
         when Near_Limit => "near_limit: " & Image (N.Input));

   function Value (R : Measured_Result) return Real is
   begin
      if not R.Ok then
         raise Unavailable_Value with Message (R.Fault);
      end if;
      return R.Value;
   end Value;

   function Std_Dev (R : Measured_Result) return Real is
   begin
      if not R.Ok then
         raise Unavailable_Value with Message (R.Fault);
      end if;
      return R.Std_Dev;
   end Std_Dev;

   function Note_Of (R : Measured_Result) return Note is
   begin
      if not R.Ok then
         raise Unavailable_Value with Message (R.Fault);
      end if;
      return R.Output;
   end Note_Of;

   --  C * prod(X(I) ** (Pw(I) / 2)), scaled by powers of two so that the
   --  intermediate values stay in range. Ok is False when the result is
   --  outside the range of Wide.
   procedure Monomial
     (X : Wide_Values; Pw : Powers; C : Wide; Y : out Wide; Ok : out Boolean);

   procedure Monomial
     (X : Wide_Values; Pw : Powers; C : Wide; Y : out Wide; Ok : out Boolean)
   is
      M    : Wide := C;
      E    : Integer := 0;
      Half : Integer;
   begin
      Y := 0.0;
      Ok := True;
      for I in X'Range loop
         if Pw (I) /= 0 then
            if X (I) = 0.0 and then Pw (I) > 0 then
               return;
            end if;
            M :=
              M
              * Wide_Elementary."**"
                  (abs Wide'Fraction (X (I)), Wide (Pw (I)) / 2.0);
            if X (I) < 0.0 and then Pw (I) mod 4 /= 0 then
               M := -M;
            end if;
            E := E + Wide'Exponent (X (I)) * Pw (I) + 2 * Wide'Exponent (M);
            M := Wide'Fraction (M);
         end if;
      end loop;
      if E mod 2 /= 0 then
         M := M * Wide_Elementary.Sqrt (2.0);
      end if;
      Half := (E - (E mod 2)) / 2;
      if Half > Wide'Machine_Emax - 2 then
         Ok := False;
      elsif Half > -(Wide'Machine_Emax + Wide'Machine_Mantissa + 2) then
         Y := Wide'Scaling (M, Half);
      end if;
   end Monomial;

   --  Index of the first input with a bad Std_Dev, or 0 when all are good.
   function Bad_Std_Dev (A : Measured_Array) return Natural;

   function Bad_Std_Dev (A : Measured_Array) return Natural is
   begin
      for I in 1 .. A'Length loop
         if not Finite (A (A'First + I - 1).Std_Dev)
           or else A (A'First + I - 1).Std_Dev < 0.0
         then
            return I;
         end if;
      end loop;
      return 0;
   end Bad_Std_Dev;

   --  True when the first N rows and columns of Corr are not a valid
   --  correlation matrix.
   function Bad_Correlation
     (Corr : Correlation_Matrix; N : Natural) return Boolean;

   function Bad_Correlation
     (Corr : Correlation_Matrix; N : Natural) return Boolean is
   begin
      for I in 1 .. N loop
         for J in 1 .. N loop
            if not Finite (Corr (I, J))
              or else abs Corr (I, J) > 1.0
              or else Corr (I, J) /= Corr (J, I)
              or else (I = J and then Corr (I, J) /= 1.0)
            then
               return True;
            end if;
         end loop;
      end loop;
      return False;
   end Bad_Correlation;

   --  Scale * sqrt (sum of W(I) W(J) Corr(I,J) / Scale**2), same order.
   function Combine
     (W : Wide_Values; Corr : Correlation_Matrix; Scale : Wide) return Wide;

   function Combine
     (W : Wide_Values; Corr : Correlation_Matrix; Scale : Wide) return Wide
   is
      Sum : Wide := 0.0;
   begin
      for I in W'Range loop
         for J in W'Range loop
            Sum :=
              Sum + (W (I) / Scale) * Wide (Corr (I, J)) * (W (J) / Scale);
         end loop;
      end loop;
      return Scale * Wide_Elementary.Sqrt (Wide'Max (Sum, 0.0));
   end Combine;

   function Propagate
     (A      : Measured_Array;
      P      : Powers;
      Labels : Names;
      R      : Rules;
      Plain  : Result;
      Corr   : Correlation_Matrix;
      Pole   : Boolean := False) return Measured_Result
   is
      N        : constant Natural := A'Length;
      X        : Wide_Values (1 .. N);
      W        : Wide_Values (1 .. N);
      Out_Note : Note;
      Res      : Measured_Result (True) :=
        (Ok       => True,
         Value    => 0.0,
         Std_Dev  => 0.0,
         Count    => N,
         Gradient => [others => 0.0],
         Output   => (others => <>));
      Scale    : Wide := 0.0;
      Sum      : Wide := 0.0;
      Slope    : Wide;
      Good     : Boolean;
      Bad      : Natural;
      Limit    : constant Wide := Wide (Real'Last);
   begin
      if not Plain.Ok then
         return (False, Plain.Fault);
      end if;
      Res.Value := Plain.Value;
      for I in 1 .. N loop
         X (I) := Wide (A (A'First + I - 1).Value);
      end loop;
      Bad := Bad_Std_Dev (A);
      if Bad /= 0 then
         return
           (False,
            Invalid
              (Image (Labels (Bad)),
               "Std_Dev must be finite and not negative"));
      end if;
      if Bad_Correlation (Corr, N) then
         return
           (False,
            Invalid
              ("correlation", "must be finite, symmetric with unit diagonal"));
      end if;
      for I in 1 .. N loop
         declare
            U  : constant Wide := Wide (A (A'First + I - 1).Std_Dev);
            Pw : Powers := P;
         begin
            if U > 0.0 and then abs X (I) / 2.0 <= U then
               if Pole and then I = N then
                  return
                    (False,
                     No_Value_Error
                       ("unavailable: "
                        & Image (Labels (I))
                        & " uncertainty crosses the excluded zero pole"));
               elsif R (I) /= F and then Out_Note.Kind = No_Note then
                  Out_Note := (Near_Limit, Labels (I));
               end if;
            end if;
            Pw (I) := Pw (I) - 2;
            Monomial (X, Pw, Wide (P (I)) / 2.0, Slope, Good);
            if not Good or else abs Slope > Limit then
               return
                 (False,
                  No_Value_Error
                    ("unavailable: slope of " & Image (Labels (I))));
            end if;
            Res.Gradient (I) := Real (Slope);
            W (I) := Slope * U;
            Scale := Wide'Max (Scale, abs W (I));
         end;
      end loop;
      if Scale > 0.0 then
         Sum := Combine (W, Corr, Scale);
         if not Wide_Finite (Sum) or else Sum > Limit then
            return
              (False,
               No_Value_Error
                 ("unavailable: the standard deviation is not finite"));
         end if;
         Res.Std_Dev := Real (Sum);
      end if;
      Res.Output := Out_Note;
      return Res;
   end Propagate;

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

   function Grashof
     (G, Beta, Dt, L, Nu : Measured; Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([G, Beta, Dt, L, Nu],
          [2, 2, 2, 6, -4],
          [+"g", +"beta", +"dt", +"l", +"nu"],
          [P, F, F, P, P],
          Grashof (G.Value, Beta.Value, Dt.Value, L.Value, Nu.Value),
          Corr));

   function Rayleigh
     (G, Beta, Dt, L, Nu, Alpha : Measured;
      Corr                      : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([G, Beta, Dt, L, Nu, Alpha],
          [2, 2, 2, 6, -2, -2],
          [+"g", +"beta", +"dt", +"l", +"nu", +"alpha"],
          [P, F, F, P, P, P],
          Rayleigh
            (G.Value, Beta.Value, Dt.Value, L.Value, Nu.Value, Alpha.Value),
          Corr));

   function Richardson
     (G, Beta, Dt, L, V : Measured; Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([G, Beta, Dt, L, V],
          [2, 2, 2, 2, -4],
          [+"g", +"beta", +"dt", +"l", +"v"],
          [P, F, F, P, P],
          Richardson (G.Value, Beta.Value, Dt.Value, L.Value, V.Value),
          Corr));

   function Eckert
     (V, Cp, Dt : Measured; Corr : Correlation_Matrix := Independent)
      return Measured_Result
   is (Propagate
         ([V, Cp, Dt],
          [4, -2, -2],
          [+"v", +"cp", +"dt"],
          [N, P, F],
          Eckert (V.Value, Cp.Value, Dt.Value),
          Corr,
          Pole => True));

end Ricemath_Dimensional.Convection;
