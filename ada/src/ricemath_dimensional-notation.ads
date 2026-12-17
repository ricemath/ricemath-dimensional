--  Port of src/notation.rs: the text form of a dimension, for example
--  "M L^-1 T^-2". Text is UTF-8; the symbol of Theta is the two bytes of
--  U+0398.

with Ricemath_Dimensional.Matrix;

package Ricemath_Dimensional.Notation
  with SPARK_Mode => Off  --  checked integer arithmetic
is
   package Text_Results is new Matrix.Results (Text);

   --  The symbols of the nonzero exponents in base order, separated by one
   --  space; "^" and the exponent unless it is 1; "1" for a dimensionless
   --  value. Capacity is the size of the output buffer in bytes.
   --  Invalid_Input "buf" when the text is longer than Capacity.
   function Format_Dimension
     (D : Dimension; Capacity : Natural) return Text_Results.Result;

   --  Tokens are separated by spaces, "*" or U+00B7; a token is a symbol
   --  with an optional "^" and a signed integer. "Theta" means U+0398;
   --  "1" alone is the dimensionless value; repeated symbols add up.
   --  Invalid_Input "text" for any other text; No_Value when an exponent
   --  sum does not fit.
   function Parse_Dimension
     (Item : String) return Matrix.Dimension_Results.Result;
end Ricemath_Dimensional.Notation;
