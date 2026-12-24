generic
   type Real is digits <>;
package Ricemath_Dimensional.Convection with
    SPARK_Mode => Off  --  float arithmetic
is
   type Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Fault : Error;
      end case;
   end record;
   type Values is array (Positive range <>) of Real;
   type Rule is (P, N, F);
   type Rules is array (Positive range <>) of Rule;
   type Names is array (Positive range <>) of Text;
   --  Check A in signature order, then prod(Num)/prod(Den), optionally rooted.
   --  P: finite > 0; N: finite >= 0; F: finite. Invalid_Input names the
   --  first invalid input. No_Value means that the result is not finite.
   function Compute
     (A, Num, Den        : Values;
      Labels             : Names;
      R                  : Rules;
      Root, Nonzero_Last : Boolean := False) return Result;

   --  Measured inputs. Std_Dev is in the units of Value; zero means exact. A
   --  temperature difference keeps its difference units and is never offset.
   Max_Inputs        : constant := 8;
   type Measured is record
      Value   : Real;
      Std_Dev : Real := 0.0;
   end record;
   type Measured_Array is array (Positive range <>) of Measured;
   --  Twice the exponent of each input in the defining product.
   type Wide_Values is array (Positive range <>) of Long_Long_Float;
   type Powers is array (Positive range <>) of Integer;
   --  Rows and columns beyond the number of inputs are ignored.
   type Correlation_Matrix is array (1 .. Max_Inputs, 1 .. Max_Inputs) of Real;
   type Gradient_Values is array (1 .. Max_Inputs) of Real;
   --  The independent case: ones on the diagonal and zeros elsewhere.
   function Independent return Correlation_Matrix;
   type Note_Kind is (No_Note, Near_Limit);
   --  Near_Limit: Input has a two-standard-deviation interval that leaves its
   --  valid range. The result is still complete.
   type Note is record
      Kind  : Note_Kind := No_Note;
      Input : Text;
   end record;
   function Image (N : Note) return String;
   --  Raised when a value of an unavailable output is read.
   Unavailable_Value : exception;
   --  Ok: value, deviation, the full gradient in argument order (Count
   --  entries, exact inputs included) and the note of this output.
   --  Not Ok: Fault holds the plain failure, Std_Dev, or the reason that the
   --  output is unavailable.
   type Measured_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value    : Real;
            Std_Dev  : Real;
            Count    : Natural range 0 .. Max_Inputs;
            Gradient : Gradient_Values;
            Output   : Note;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  These raise Unavailable_Value when the output is not available.
   function Value (R : Measured_Result) return Real;
   function Std_Dev (R : Measured_Result) return Real;
   function Note_Of (R : Measured_Result) return Note;
   --  Propagate the deviations of A through the product with twice-exponents
   --  P. Plain is the plain call at the nominal values; its failure is kept.
   --  Pole: the last input has an excluded zero; an interval that reaches it
   --  makes the output unavailable.
   function Propagate
     (A      : Measured_Array;
      P      : Powers;
      Labels : Names;
      R      : Rules;
      Plain  : Result;
      Corr   : Correlation_Matrix;
      Pole   : Boolean := False) return Measured_Result;
   --  All results are dimensionless; No_Value means result overflow.
   --  Signed beta and dt are valid.
   --  Gr = g beta dt l**3 / nu**2; g m/s**2, beta 1/K, dt K,
   --  l m, nu m**2/s.
   --  Invalid_Input: first nonfinite input or nonpositive g, l, nu.
   function Grashof (G, Beta, Dt, L, Nu : Real) return Result;
   --  Ra = g beta dt l**3 / (nu alpha); units as Grashof, alpha m**2/s.
   --  Invalid_Input: first nonfinite input or nonpositive g, l, nu, alpha.
   function Rayleigh (G, Beta, Dt, L, Nu, Alpha : Real) return Result;
   --  Ri = g beta dt l / v**2; SI: g m/s**2, beta 1/K, dt K, l m, v m/s.
   --  Invalid_Input: first nonfinite input or nonpositive g, l, v.
   function Richardson (G, Beta, Dt, L, V : Real) return Result;
   --  Ec = v**2 / (cp dt); SI: v m/s, cp J/(kg K), dt K (a difference).
   --  Invalid_Input: first nonfinite input, v < 0, cp <= 0 or dt = 0.
   --  No_Value: result overflow. Signed nonzero dt is valid.
   function Eckert (V, Cp, Dt : Real) return Result;
   --  Measured forms: same names, one Measured per input in plain order.
   --  Corr defaults to independent inputs. Plain calls do not change.
   function Grashof
     (G, Beta, Dt, L, Nu : Measured; Corr : Correlation_Matrix := Independent)
      return Measured_Result;
   function Rayleigh
     (G, Beta, Dt, L, Nu, Alpha : Measured;
      Corr                      : Correlation_Matrix := Independent)
      return Measured_Result;
   function Richardson
     (G, Beta, Dt, L, V : Measured; Corr : Correlation_Matrix := Independent)
      return Measured_Result;
   function Eckert
     (V, Cp, Dt : Measured; Corr : Correlation_Matrix := Independent)
      return Measured_Result;
end Ricemath_Dimensional.Convection;
