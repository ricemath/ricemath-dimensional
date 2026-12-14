--  The root package: version, error values, and the public constants and
--  records of the Rust crate (src/lib.rs, src/error.rs, src/dimension.rs,
--  src/rational.rs, src/catalog.rs). An error is a value, not an exception.

package Ricemath_Dimensional
  with SPARK_Mode => On
is

   --  True when V is neither NaN nor infinite.
   generic
      type Real is digits <>;
   function Is_Finite (V : Real) return Boolean
   with SPARK_Mode => Off;  --  float arithmetic

   Version : constant String := "0.1.1";

   --  Text holder with a fixed upper bound, so that records stay definite.
   Max_Text : constant := 128;

   type Text is record
      Length : Natural range 0 .. Max_Text := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

   function To_Text (S : String) return Text
   with Pre => S'Length <= Max_Text;

   function Image (T : Text) return String
   with Post => Image'Result'Length = T.Length;

   --  The variants of the Rust Error enum.
   type Error_Kind is (Invalid_Input, No_Value);

   type Error (Kind : Error_Kind := Invalid_Input) is record
      case Kind is
         when Invalid_Input =>
            Name   : Text;
            Reason : Text;
         when No_Value =>
            Why : Text;
      end case;
   end record;

   function Invalid (Name : String; Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;

   function No_Value_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   --  The Rust Display text of an error.
   function Message (E : Error) return String;

   --  src/dimension.rs
   Base_Count : constant := 7;

   type Symbol is new Wide_Wide_String (1 .. 1);
   type Symbol_Array is array (1 .. Base_Count) of Symbol;

   Base_Symbols : constant Symbol_Array :=
     ["M", "L", "T", "I", [1 => Wide_Wide_Character'Val (16#398#)], "N", "J"];

   type Dimension is record
      M, L, T, I, Theta, N, J : Integer := 0;
   end record;

   Dimensionless             : constant Dimension := (others => 0);
   Mass                      : constant Dimension := (M => 1, others => 0);
   Length                    : constant Dimension := (L => 1, others => 0);
   Time                      : constant Dimension := (T => 1, others => 0);
   Current                   : constant Dimension := (I => 1, others => 0);
   Temperature               : constant Dimension :=
     (Theta => 1, others => 0);
   Amount                    : constant Dimension := (N => 1, others => 0);
   Luminous_Intensity        : constant Dimension := (J => 1, others => 0);
   Area                      : constant Dimension := (L => 2, others => 0);
   Volume                    : constant Dimension := (L => 3, others => 0);
   Frequency                 : constant Dimension := (T => -1, others => 0);
   Speed                     : constant Dimension :=
     (L => 1, T => -1, others => 0);
   Acceleration              : constant Dimension :=
     (L => 1, T => -2, others => 0);
   Force                     : constant Dimension :=
     (M => 1, L => 1, T => -2, others => 0);
   Pressure                  : constant Dimension :=
     (M => 1, L => -1, T => -2, others => 0);
   Energy                    : constant Dimension :=
     (M => 1, L => 2, T => -2, others => 0);
   Power                     : constant Dimension :=
     (M => 1, L => 2, T => -3, others => 0);
   Density                   : constant Dimension :=
     (M => 1, L => -3, others => 0);
   Dynamic_Viscosity         : constant Dimension :=
     (M => 1, L => -1, T => -1, others => 0);
   Diffusivity               : constant Dimension :=
     (L => 2, T => -1, others => 0);
   Surface_Tension           : constant Dimension :=
     (M => 1, T => -2, others => 0);
   Specific_Heat             : constant Dimension :=
     (L => 2, T => -2, Theta => -1, others => 0);
   Thermal_Conductivity      : constant Dimension :=
     (M => 1, L => 1, T => -3, Theta => -1, others => 0);
   Heat_Transfer_Coefficient : constant Dimension :=
     (M => 1, T => -3, Theta => -1, others => 0);
   Expansion_Coefficient     : constant Dimension :=
     (Theta => -1, others => 0);

   --  src/matrix.rs
   Max_Variables : constant := 16;
   Max_Exponent  : constant := 16;

   --  src/rational.rs
   type Rational is record
      Num : Long_Long_Integer := 0;
      Den : Long_Long_Integer := 1;
   end record;

   Rational_Zero : constant Rational := (Num => 0, Den => 1);
   Rational_One  : constant Rational := (Num => 1, Den => 1);

   --  src/catalog.rs
   Max_Factors : constant := 8;

   type Factor is record
      Name     : Text;
      Dim      : Dimension;
      Exponent : Integer := 0;
   end record;

   type Factor_Array is array (1 .. Max_Factors) of Factor;

   type Number is record
      Symbol        : Text;
      Name          : Text;
      Function_Name : Text;
      Definition    : Text;
      Denominator   : Integer := 1;
      Factor_Count  : Natural range 0 .. Max_Factors := 0;
      Factors       : Factor_Array;
   end record;

end Ricemath_Dimensional;
