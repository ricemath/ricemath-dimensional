package body Ricemath_Dimensional
  with SPARK_Mode => On
is

   function To_Text (S : String) return Text is
      Result : Text;
   begin
      Result.Length := S'Length;
      Result.Data (1 .. S'Length) := S;
      return Result;
   end To_Text;

   function Image (T : Text) return String
   is (T.Data (1 .. T.Length));

   function Invalid (Name : String; Reason : String) return Error
   is (Kind   => Invalid_Input,
       Name   => To_Text (Name),
       Reason => To_Text (Reason));

   function No_Value_Error (Reason : String) return Error
   is (Kind => No_Value, Why => To_Text (Reason));

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input =>
            return "invalid input " & Image (E.Name) & ": " & Image (E.Reason);

         when No_Value      =>
            return "no value: " & Image (E.Why);
      end case;
   end Message;

   function Is_Finite (V : Real) return Boolean
   with SPARK_Mode => Off  --  float arithmetic
   is
   begin
      return V = V and then abs V <= Real'Last;
   end Is_Finite;

end Ricemath_Dimensional;
