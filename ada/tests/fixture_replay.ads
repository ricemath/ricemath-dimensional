--  The replay helper of the float fixture files (tests/common/mod.rs,
--  function replay). Values are Long_Float: the test converts them to the
--  type under test. Rules of a value row, with unit = eps * scale + tiny and
--  bound = k * unit:
--    route O: the result has the bits of the oracle value, or
--             abs (y - o) <= bound;
--    route X: abs (y - x) <= bound + abs (x - o), where the row has an x;
--    route P: for the rows of one group with mono "up", in file order, no
--             step down larger than 2 * the larger of the two bounds.
--  A NaN never passes a bound. An error row must give an error of the
--  expected kind; "InvalidInput:name" also needs the same name.

with Ada.Strings.Unbounded;
with Fixture_Reader;

package Fixture_Replay is

   use Ada.Strings.Unbounded;

   type Float_Array is array (Positive range <>) of Long_Float;

   type Outcome_Kind is (Value, Invalid_Input, No_Value);

   type Outcome (Kind : Outcome_Kind := Value) is record
      case Kind is
         when Value =>
            Result : Long_Float;

         when Invalid_Input =>
            Name : Unbounded_String;

         when No_Value =>
            null;
      end case;
   end record;

   type Evaluator is access function (Args : Float_Array) return Outcome;

   type Report is record
      Rows       : Natural := 0;
      Error_Rows : Natural := 0;
      X_Rows     : Natural := 0;
      Failures   : Natural := 0;
      First      : Unbounded_String;
   end record;

   --  The comparison rules.
   function Within (Err : Long_Float; Bound : Long_Float) return Boolean
   is (Err <= Bound);

   function Route_O
     (Y, O, Bound : Long_Float) return Boolean
   is (Y = O or else Within (abs (Y - O), Bound));

   function Route_X
     (Y, X, O, Bound : Long_Float) return Boolean
   is (Within (abs (Y - X), Bound + abs (X - O)));

   --  Replays every row of Function_Name; Epsilon and Tiny belong to the
   --  type under test. The first failure is in Report.First.
   function Replay
     (Data          : Fixture_Reader.Table;
      Function_Name : String;
      Epsilon       : Long_Float;
      Tiny          : Long_Float;
      Eval          : Evaluator) return Report;

end Fixture_Replay;
