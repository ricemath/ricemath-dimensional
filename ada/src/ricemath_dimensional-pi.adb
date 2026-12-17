package body Ricemath_Dimensional.Pi
  with SPARK_Mode => Off  --  checked integer arithmetic
is
   use Natural_Results;

   function Check_Indices
     (Count : Natural; Indices : Column_Array; Name : String)
      return Natural_Results.Result;
   function Columns
     (Vars : Dimension_Array; Indices : Column_Array) return Dimension_Array;
   function Rank_Of (Cols : Dimension_Array) return Natural_Results.Result;
   function Check_Repeating
     (Vars : Dimension_Array; Repeating : Column_Array; Total : Natural)
      return Natural_Results.Result;

   --  Vars (I) with a 0-based index I.
   function At_Index (Vars : Dimension_Array; I : Natural) return Dimension
   is (Vars (Vars'First + I));

   function Out_Error return Error
   is (Invalid ("out", "must hold rank indices"));

   --  Each index is below Count and none is twice.
   function Check_Indices
     (Count : Natural; Indices : Column_Array; Name : String)
      return Natural_Results.Result
   is
      Seen : array (0 .. Max_Variables - 1) of Boolean := [others => False];
   begin
      for I of Indices loop
         if I >= Count then
            return
              (False,
               Invalid
                 (Name, "an index is not less than the number of variables"));
         elsif Seen (I) then
            return (False, Invalid (Name, "an index is twice in it"));
         end if;
         Seen (I) := True;
      end loop;
      return (True, 0);
   end Check_Indices;

   --  The variables at Indices, in that order.
   function Columns
     (Vars : Dimension_Array; Indices : Column_Array) return Dimension_Array
   is
      Result : Dimension_Array (1 .. Indices'Length);
   begin
      for K in Result'Range loop
         Result (K) := At_Index (Vars, Indices (Indices'First + K - 1));
      end loop;
      return Result;
   end Columns;

   function Rank_Of (Cols : Dimension_Array) return Natural_Results.Result
   is (if Cols'Length = 0 then (True, 0) else Rank (Cols));

   function Default_Repeating
     (Vars : Dimension_Array; Output : in out Column_Array)
      return Natural_Results.Result
   is
      Checked : constant Natural_Results.Result := Check_Variables (Vars);
      Form    : Echelon_Results.Result;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      Form := Make_Echelon (Vars);
      if not Form.Ok then
         return (False, Form.Err);
      elsif Output'Length < Rank (Form.Value) then
         return (False, Out_Error);
      end if;
      declare
         P : constant Column_Array := Pivots (Form.Value);
      begin
         for K in P'Range loop
            Output (Output'First + K - P'First) := P (K);
         end loop;
      end;
      return (True, Rank (Form.Value));
   end Default_Repeating;

   function Repeating_By_Preference
     (Vars   : Dimension_Array;
      Order  : Column_Array;
      Output : in out Column_Array) return Natural_Results.Result
   is
      Checked : Natural_Results.Result := Check_Variables (Vars);
      Form    : Echelon_Results.Result;
   begin
      if not Checked.Ok then
         return Checked;
      elsif Order'Length /= Vars'Length then
         return
           (False,
            Invalid
              ("order", "must be a permutation of the variable indices"));
      end if;
      Checked := Check_Indices (Vars'Length, Order, "order");
      if not Checked.Ok then
         return Checked;
      end if;
      Form := Make_Echelon (Columns (Vars, Order));
      if not Form.Ok then
         return (False, Form.Err);
      elsif Output'Length < Rank (Form.Value) then
         return (False, Out_Error);
      end if;
      declare
         P : constant Column_Array := Pivots (Form.Value);
      begin
         for K in P'Range loop
            Output (Output'First + K - P'First) := Order (Order'First + P (K));
         end loop;
      end;
      return (True, Rank (Form.Value));
   end Repeating_By_Preference;

   function Is_Repeating_Set
     (Vars : Dimension_Array; Repeating : Column_Array)
      return Boolean_Results.Result
   is
      Checked : Natural_Results.Result := Check_Variables (Vars);
      Total   : Natural_Results.Result;
      Chosen  : Natural_Results.Result;
   begin
      if not Checked.Ok then
         return (False, Checked.Err);
      end if;
      Checked := Check_Indices (Vars'Length, Repeating, "repeating");
      if not Checked.Ok then
         return (False, Checked.Err);
      end if;
      Total := Rank (Vars);
      if not Total.Ok then
         return (False, Total.Err);
      elsif Repeating'Length /= Total.Value then
         return (True, False);
      end if;
      Chosen := Rank_Of (Columns (Vars, Repeating));
      return
        (if Chosen.Ok
         then (True, Chosen.Value = Total.Value)
         else (False, Chosen.Err));
   end Is_Repeating_Set;

   --  The checks of "repeating" after Check_Variables, in Rust order.
   function Check_Repeating
     (Vars : Dimension_Array; Repeating : Column_Array; Total : Natural)
      return Natural_Results.Result
   is
      Checked : constant Natural_Results.Result :=
        Check_Indices (Vars'Length, Repeating, "repeating");
      Chosen  : Natural_Results.Result;
   begin
      if not Checked.Ok then
         return Checked;
      elsif Repeating'Length /= Total then
         return (False, Invalid ("repeating", "must hold rank indices"));
      end if;
      Chosen := Rank_Of (Columns (Vars, Repeating));
      if not Chosen.Ok then
         return Chosen;
      elsif Chosen.Value /= Total then
         return
           (False,
            Invalid
              ("repeating", "the repeating variables are not independent"));
      end if;
      return (True, 0);
   end Check_Repeating;

   function Pi_Groups
     (Vars      : Dimension_Array;
      Repeating : Column_Array;
      Output    : in out Row_List) return Natural_Results.Result
   is
      Checked : Natural_Results.Result := Check_Variables (Vars);
      Total   : Natural_Results.Result;
      Order   : Column_Array (0 .. Vars'Length - 1);
      Next    : Natural := 0;
      Form    : Echelon_Results.Result;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      Total := Rank (Vars);
      if not Total.Ok then
         return Total;
      end if;
      Checked := Check_Repeating (Vars, Repeating, Total.Value);
      if not Checked.Ok then
         return Checked;
      elsif Output'Length < Vars'Length - Total.Value then
         return (False, Invalid ("out", "must hold n - rank groups"));
      end if;
      for I of Repeating loop
         Order (Next) := I;
         Next := Next + 1;
      end loop;
      for I in 0 .. Vars'Length - 1 loop
         if (for all R of Repeating => R /= I) then
            Order (Next) := I;
            Next := Next + 1;
         end if;
      end loop;
      Form := Make_Echelon (Columns (Vars, Order));
      if not Form.Ok then
         return (False, Form.Err);
      end if;
      for G in 0 .. Vars'Length - Total.Value - 1 loop
         declare
            Row    : Exponent_Row renames Output (Output'First + G);
            At_Col : constant Natural := Total.Value + G;
         begin
            Row := [others => Rational_Zero];
            for P in 0 .. Total.Value - 1 loop
               declare
                  Neg : constant Rational_Results.Result :=
                    Checked_Neg (Entry_At (Form.Value, P, At_Col));
               begin
                  if not Neg.Ok then
                     return (False, Neg.Err);
                  end if;
                  Row (Repeating (Repeating'First + P)) := Neg.Value;
               end;
            end loop;
            Row (Order (At_Col)) := Rational_One;
         end;
      end loop;
      return (True, Vars'Length - Total.Value);
   end Pi_Groups;
end Ricemath_Dimensional.Pi;
