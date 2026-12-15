--  Replay of the exact fixture rows of rank, nullspace_basis,
--  product_dimension, format_dimension and parse_dimension, and ports of
--  the Rust tests of src/matrix.rs, src/notation.rs and src/nullspace.rs.
--  These functions use no float: the f64 and f32 replays are the same.

with AUnit.Test_Cases;

package Exact_Tests is

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String;

   overriding
   procedure Register_Tests (T : in out Case_Type);

end Exact_Tests;
