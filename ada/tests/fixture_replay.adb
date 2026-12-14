with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Strings.Hash;

package body Fixture_Replay is

   use Fixture_Reader;

   type Pair is record
      Y, Bound : Long_Float;
   end record;

   package Pair_Maps is new
     Ada.Containers.Indefinite_Hashed_Maps
       (String, Pair, Ada.Strings.Hash, "=");

   Col_Function : constant := 1;
   Col_Args     : constant := 2;
   Col_Error    : constant := 3;
   Col_O        : constant := 4;
   Col_Scale    : constant := 5;
   Col_K        : constant := 6;
   Col_X        : constant := 7;
   Col_Mono     : constant := 8;
   Col_Group    : constant := 9;

   function Field (Row : Field_Vectors.Vector; Col : Positive) return String
   is (To_String (Row (Col)));

   function Number
     (Row : Field_Vectors.Vector; Col : Positive) return Long_Float
   is (Parse_Float (Field (Row, Col)).Value);

   function Arguments (Text : String) return Float_Array is
      Count : Natural := 1;
   begin
      for C of Text loop
         if C = ',' then
            Count := Count + 1;
         end if;
      end loop;
      declare
         Result : Float_Array (1 .. Count);
         Index  : Positive := 1;
         First  : Positive := Text'First;
      begin
         for I in Text'Range loop
            if Text (I) = ',' then
               Result (Index) := Parse_Float (Text (First .. I - 1)).Value;
               Index := Index + 1;
               First := I + 1;
            end if;
         end loop;
         Result (Index) := Parse_Float (Text (First .. Text'Last)).Value;
         return Result;
      end;
   end Arguments;

   procedure Fail (R : in out Report; Text : String) is
   begin
      R.Failures := R.Failures + 1;
      if R.Failures = 1 then
         R.First := To_Unbounded_String (Text);
      end if;
   end Fail;

   function Error_Matches (Want : String; Got : Outcome) return Boolean
   is (if Want'Length > 13
         and then Want (Want'First .. Want'First + 12) = "InvalidInput:"
       then Got.Kind = Invalid_Input
         and then To_String (Got.Name) = Want (Want'First + 13 .. Want'Last)
       else Got.Kind = No_Value);

   procedure Check_Value
     (Row     : Field_Vectors.Vector;
      Y       : Long_Float;
      Unit    : Long_Float;
      Last    : in out Pair_Maps.Map;
      R       : in out Report)
   is
      O     : constant Long_Float := Number (Row, Col_O);
      K     : constant Long_Float := Number (Row, Col_K);
      Bound : constant Long_Float := K * Unit;
      X     : constant Float_Field := Parse_Float (Field (Row, Col_X));
      Group : constant String := Field (Row, Col_Group);
      Where : constant String :=
        Field (Row, Col_Function) & "(" & Field (Row, Col_Args) & ")";
   begin
      if not Route_O (Y, O, Bound) then
         Fail (R, "route O: " & Where);
      end if;
      if X.Kind = Present then
         R.X_Rows := R.X_Rows + 1;
         if not Route_X (Y, X.Value, O, Bound) then
            Fail (R, "route X: " & Where);
         end if;
      end if;
      if Field (Row, Col_Mono) = "up" then
         if Last.Contains (Group) then
            declare
               Before : constant Pair := Last.Element (Group);
            begin
               if not Within
                   (Before.Y - Y, 2.0 * Long_Float'Max (Bound, Before.Bound))
               then
                  Fail (R, "route P: group " & Group);
               end if;
            end;
         end if;
         Last.Include (Group, (Y, Bound));
      end if;
   end Check_Value;

   function Replay
     (Data          : Fixture_Reader.Table;
      Function_Name : String;
      Epsilon       : Long_Float;
      Tiny          : Long_Float;
      Eval          : Evaluator) return Report
   is
      R    : Report;
      Last : Pair_Maps.Map;
   begin
      for Row of Data.Rows loop
         if Field (Row, Col_Function) = Function_Name then
            R.Rows := R.Rows + 1;
            declare
               Got  : constant Outcome :=
                 Eval (Arguments (Field (Row, Col_Args)));
               Want : constant String := Field (Row, Col_Error);
            begin
               if Want /= "-" then
                  R.Error_Rows := R.Error_Rows + 1;
                  if not Error_Matches (Want, Got) then
                     Fail
                       (R, "expected " & Want & ": " & Field (Row, Col_Args));
                  end if;
               elsif Got.Kind /= Value then
                  Fail (R, "unexpected error: " & Field (Row, Col_Args));
               else
                  Check_Value
                    (Row, Got.Result,
                     Epsilon * Number (Row, Col_Scale) + Tiny, Last, R);
               end if;
            end;
         end if;
      end loop;
      return R;
   end Replay;

end Fixture_Replay;
