package body Ricemath_Dimensional.Nullspace
  with SPARK_Mode => Off  --  checked integer arithmetic
is
   use Long_Results;

   function Checked_Gcd (A, B : Long_Long_Integer) return Result is
   begin
      declare
         X : Long_Long_Integer := abs A;
         Y : Long_Long_Integer := abs B;
         R : Long_Long_Integer;
      begin
         while Y /= 0 loop
            R := X rem Y;
            X := Y;
            Y := R;
         end loop;
         return (True, X);
      end;
   exception
      when Constraint_Error =>
         return (False, Too_Large);
   end Checked_Gcd;

   function Checked_Lcm (A, B : Long_Long_Integer) return Result is
      G : Result;
   begin
      if A = 0 or else B = 0 then
         return (True, 0);
      end if;
      G := Checked_Gcd (A, B);
      return (if G.Ok then (True, abs A / G.Value * abs B) else G);
   exception
      when Constraint_Error =>
         return (False, Too_Large);
   end Checked_Lcm;

   type Rational_Vector is array (0 .. Max_Variables - 1) of Rational;

   --  Scales the values by the lcm of the denominators, then divides by
   --  the gcd of the results.
   function Primitive
     (Values : Rational_Vector; Width : Natural) return Vector_Results.Result;
   function Primitive
     (Values : Rational_Vector; Width : Natural) return Vector_Results.Result
   is
      Multiple : Long_Long_Integer := 1;
      Ints     : Vector := [others => 0];
      Divisor  : Long_Long_Integer := 0;
   begin
      for J in 0 .. Width - 1 loop
         declare
            L : constant Long_Results.Result :=
              Checked_Lcm (Multiple, Values (J).Den);
         begin
            if not L.Ok then
               return (False, L.Err);
            end if;
            Multiple := L.Value;
         end;
      end loop;
      for J in 0 .. Width - 1 loop
         Ints (J) := Values (J).Num * (Multiple / Values (J).Den);
      end loop;
      for J in 0 .. Width - 1 loop
         declare
            G : constant Long_Results.Result :=
              Checked_Gcd (Divisor, Ints (J));
         begin
            if not G.Ok then
               return (False, G.Err);
            end if;
            Divisor := G.Value;
         end;
      end loop;
      if Divisor = 0 then
         return (False, Too_Large);
      end if;
      for J in 0 .. Width - 1 loop
         Ints (J) := Ints (J) / Divisor;
      end loop;
      return (True, Ints);
   exception
      when Constraint_Error =>
         return (False, Too_Large);
   end Primitive;

   function Nullspace_Basis
     (Vars : Dimension_Array; Output : in out Vector_Array)
      return Natural_Results.Result
   is
      Made    : constant Echelon_Results.Result := Make_Echelon (Vars);
      Written : Natural := 0;
   begin
      if not Made.Ok then
         return (False, Made.Err);
      end if;
      declare
         E     : constant Echelon := Made.Value;
         Count : constant Natural := E.Variables - E.Rank;
      begin
         if Output'Length < Count then
            return
              (False, Invalid ("out", "must hold vars.len() - rank vectors"));
         end if;
         for Free in 0 .. E.Variables - 1 loop
            if not (for some R in 0 .. E.Rank - 1 => E.Pivots (R) = Free) then
               declare
                  Values : Rational_Vector := [others => Rational_Zero];
               begin
                  Values (Free) := Rational_One;
                  for R in 0 .. E.Rank - 1 loop
                     declare
                        N : constant Rational_Results.Result :=
                          Checked_Neg (Entry_At (E, R, Free));
                     begin
                        if not N.Ok then
                           return (False, N.Err);
                        end if;
                        Values (E.Pivots (R)) := N.Value;
                     end;
                  end loop;
                  declare
                     V : constant Vector_Results.Result :=
                       Primitive (Values, E.Variables);
                  begin
                     if not V.Ok then
                        return (False, V.Err);
                     end if;
                     Output (Output'First + Written) := V.Value;
                     Written := Written + 1;
                  end;
               end;
            end if;
         end loop;
         return (True, Count);
      end;
   end Nullspace_Basis;
end Ricemath_Dimensional.Nullspace;
