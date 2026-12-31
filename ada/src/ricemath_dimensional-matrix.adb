package body Ricemath_Dimensional.Matrix
  with SPARK_Mode => Off  --  checked 128-bit integer arithmetic
is
   use Rational_Results;

   function Too_Large return Error
   is (No_Value_Error ("an exact result does not fit in its integer type"));

   function Gcd (A, B : Wide) return Wide;
   function Gcd (A, B : Wide) return Wide is
      X : Wide := abs A;
      Y : Wide := abs B;
      R : Wide;
   begin
      while Y /= 0 loop
         R := X mod Y;
         X := Y;
         Y := R;
      end loop;
      return X;
   end Gcd;

   function Reduce (Num, Den : Wide) return Result is
   begin
      if Den = 0 then
         return (False, Invalid ("divisor", "must not be 0"));
      end if;
      declare
         G    : constant Wide := Gcd (Num, Den);
         Sign : constant Wide := (if Den < 0 then -1 else 1);
      begin
         return
           (True,
            (Num => Long_Long_Integer (Num / G * Sign),
             Den => Long_Long_Integer (Den / G * Sign)));
      end;
   exception
      when Constraint_Error =>
         return (False, Too_Large);
   end Reduce;

   function W (R : Rational) return Wide
   is (Wide (R.Num));
   function V (R : Rational) return Wide
   is (Wide (R.Den));

   function Checked_Add (A, B : Rational) return Result
   is (Reduce (W (A) * V (B) + W (B) * V (A), V (A) * V (B)));

   function Checked_Sub (A, B : Rational) return Result
   is (Reduce (W (A) * V (B) - W (B) * V (A), V (A) * V (B)));

   function Checked_Mul (A, B : Rational) return Result
   is (Reduce (W (A) * W (B), V (A) * V (B)));

   function Dimension_Product
     (A, B : Dimension) return Dimension_Results.Result
   is
      Left   : constant Exponent_Array := To_Array (A);
      Right  : constant Exponent_Array := To_Array (B);
      Output : Exponent_Array;
   begin
      for I in Output'Range loop
         Output (I) := Integer (Wide (Left (I)) + Wide (Right (I)));
      end loop;
      return (True, To_Dimension (Output));
   exception
      when Constraint_Error =>
         return (False, Too_Large);
   end Dimension_Product;

   function Dimension_Quotient
     (A, B : Dimension) return Dimension_Results.Result
   is
      Left   : constant Exponent_Array := To_Array (A);
      Right  : constant Exponent_Array := To_Array (B);
      Output : Exponent_Array;
   begin
      for I in Output'Range loop
         Output (I) := Integer (Wide (Left (I)) - Wide (Right (I)));
      end loop;
      return (True, To_Dimension (Output));
   exception
      when Constraint_Error =>
         return (False, Too_Large);
   end Dimension_Quotient;

   function Dimension_Power
     (A : Dimension; K : Integer) return Dimension_Results.Result
   is
      Input  : constant Exponent_Array := To_Array (A);
      Output : Exponent_Array;
   begin
      for I in Output'Range loop
         Output (I) := Integer (Wide (Input (I)) * Wide (K));
      end loop;
      return (True, To_Dimension (Output));
   exception
      when Constraint_Error =>
         return (False, Too_Large);
   end Dimension_Power;

   function Checked_Div (A, B : Rational) return Result
   is (Reduce (W (A) * V (B), V (A) * W (B)));

   function Checked_Neg (A : Rational) return Result
   is (Reduce (-W (A), V (A)));

   function Sub_Mul (A, F, P : Rational) return Result is
   begin
      declare
         Den : constant Wide := V (F) * V (P);
      begin
         return Reduce (W (A) * Den - W (F) * W (P) * V (A), V (A) * Den);
      end;
   exception
      when Constraint_Error =>
         return (False, Too_Large);
   end Sub_Mul;

   function Check_Variables
     (Vars : Dimension_Array) return Natural_Results.Result is
   begin
      if Vars'Length = 0 or else Vars'Length > Max_Variables then
         return (False, Invalid ("vars", "must hold 1 to 16 variables"));
      end if;
      for D of Vars loop
         for E of To_Array (D) loop
            if abs (Long_Long_Integer (E)) > Max_Exponent then
               return
                 (False,
                  Invalid
                    ("vars", "an exponent is larger than 16 in magnitude"));
            end if;
         end loop;
      end loop;
      return (True, Vars'Length);
   end Check_Variables;

   function Rank (E : Echelon) return Natural
   is (E.Rank);

   function Variables (E : Echelon) return Natural
   is (E.Variables);

   function Pivots (E : Echelon) return Column_Array
   is (Column_Array (E.Pivots (0 .. E.Rank - 1)));

   function Entry_At (E : Echelon; Row, Column : Natural) return Rational
   is (if Row < Base_Count and then Column < Max_Variables
       then E.Rows (Row, Column)
       else Rational_Zero);

   --  Makes column Column a pivot column when it has a nonzero entry.
   function Eliminate
     (E : in out Echelon; Column : Natural) return Natural_Results.Result;
   function Eliminate
     (E : in out Echelon; Column : Natural) return Natural_Results.Result
   is
      R : constant Natural := E.Rank;
      P : Natural := R;
   begin
      while P < Base_Count and then Entry_At (E, P, Column) = Rational_Zero
      loop
         P := P + 1;
      end loop;
      if P = Base_Count then
         return (True, 0);
      end if;
      for C in 0 .. Max_Variables - 1 loop
         declare
            Tmp : constant Rational := E.Rows (R, C);
         begin
            E.Rows (R, C) := E.Rows (P, C);
            E.Rows (P, C) := Tmp;
         end;
      end loop;
      declare
         Pivot : constant Rational := E.Rows (R, Column);
      begin
         for C in 0 .. Max_Variables - 1 loop
            declare
               Q : constant Result := Checked_Div (E.Rows (R, C), Pivot);
            begin
               if not Q.Ok then
                  return (False, Q.Err);
               end if;
               E.Rows (R, C) := Q.Value;
            end;
         end loop;
      end;
      for Row in 0 .. Base_Count - 1 when Row /= R loop
         declare
            F : constant Rational := E.Rows (Row, Column);
         begin
            if F /= Rational_Zero then
               for C in 0 .. Max_Variables - 1 loop
                  declare
                     Q : constant Result :=
                       Sub_Mul (E.Rows (Row, C), F, E.Rows (R, C));
                  begin
                     if not Q.Ok then
                        return (False, Q.Err);
                     end if;
                     E.Rows (Row, C) := Q.Value;
                  end;
               end loop;
            end if;
         end;
      end loop;
      E.Pivots (R) := Column;
      E.Rank := R + 1;
      return (True, 0);
   end Eliminate;

   function Make_Echelon (Vars : Dimension_Array) return Echelon_Results.Result
   is
      Checked : constant Natural_Results.Result := Check_Variables (Vars);
      Out_E   : Echelon;
   begin
      if not Checked.Ok then
         return (False, Checked.Err);
      end if;
      Out_E.Variables := Vars'Length;
      for J in Vars'Range loop
         for I in 0 .. Base_Count - 1 loop
            Out_E.Rows (I, J - Vars'First) :=
              (Num => Long_Long_Integer (To_Array (Vars (J)) (I)), Den => 1);
         end loop;
      end loop;
      for Column in 0 .. Vars'Length - 1 loop
         exit when Out_E.Rank = Base_Count;
         declare
            Step : constant Natural_Results.Result :=
              Eliminate (Out_E, Column);
         begin
            if not Step.Ok then
               return (False, Step.Err);
            end if;
         end;
      end loop;
      return (True, Out_E);
   end Make_Echelon;

   function Rank (Vars : Dimension_Array) return Natural_Results.Result is
      E : constant Echelon_Results.Result := Make_Echelon (Vars);
   begin
      return (if E.Ok then (True, E.Value.Rank) else (False, E.Err));
   end Rank;

   function Product_Dimension
     (Vars : Dimension_Array; Exponents : Integer_Array)
      return Dimension_Results.Result
   is
      Checked : constant Natural_Results.Result := Check_Variables (Vars);
      Sums    : Exponent_Array;
   begin
      if not Checked.Ok then
         return (False, Checked.Err);
      elsif Exponents'Length /= Vars'Length then
         return
           (False,
            Invalid ("exponents", "must have one exponent per variable"));
      end if;
      for I in Sums'Range loop
         declare
            Sum : Wide := 0;
         begin
            for K in Vars'Range loop
               Sum :=
                 Sum
                 + Wide (Exponents (Exponents'First + K - Vars'First))
                   * Wide (To_Array (Vars (K)) (I));
            end loop;
            Sums (I) := Integer (Sum);
         exception
            when Constraint_Error =>
               return (False, Too_Large);
         end;
      end loop;
      return (True, To_Dimension (Sums));
   end Product_Dimension;
end Ricemath_Dimensional.Matrix;
