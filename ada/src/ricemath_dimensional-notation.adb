package body Ricemath_Dimensional.Notation
  with SPARK_Mode => Off  --  checked integer arithmetic
is
   use Matrix;

   Theta_Bytes : constant String :=
     [Character'Val (16#CE#), Character'Val (16#98#)];

   type Symbol_Texts is array (0 .. Base_Count - 1) of String (1 .. 2);
   Symbols : constant Symbol_Texts :=
     ["M ", "L ", "T ", "I ", Theta_Bytes, "N ", "J "];

   function Symbol_Image (I : Natural) return String
   is (if Symbols (I) (2) = ' ' then Symbols (I) (1 .. 1) else Symbols (I));

   function Format_Dimension
     (D : Dimension; Capacity : Natural) return Text_Results.Result
   is
      Exps : constant Exponent_Array := To_Array (D);
      Buf  : Text;

      function Append (S : String) return Boolean;
      function Append (S : String) return Boolean is
      begin
         if Buf.Length + S'Length > Capacity then
            return False;
         end if;
         Buf.Data (Buf.Length + 1 .. Buf.Length + S'Length) := S;
         Buf.Length := Buf.Length + S'Length;
         return True;
      end Append;

      Too_Short : constant Text_Results.Result :=
        (False, Invalid ("buf", "is too short for the text"));
   begin
      for I in Exps'Range when Exps (I) /= 0 loop
         if (Buf.Length /= 0 and then not Append (" "))
           or else not Append (Symbol_Image (I))
         then
            return Too_Short;
         end if;
         if Exps (I) /= 1 then
            declare
               Img : constant String :=
                 Long_Long_Integer'Image (abs Long_Long_Integer (Exps (I)));
            begin
               if not Append ("^")
                 or else (Exps (I) < 0 and then not Append ("-"))
                 or else not Append (Img (Img'First + 1 .. Img'Last))
               then
                  return Too_Short;
               end if;
            end;
         end if;
      end loop;
      if Buf.Length = 0 and then not Append ("1") then
         return Too_Short;
      end if;
      return (True, Buf);
   end Format_Dimension;

   Bad_Text : constant Dimension_Results.Result :=
     (False, Invalid ("text", "must follow the dimension notation grammar"));

   --  Value of an exponent text, or False when it is not an i32.
   procedure Exponent_Value
     (Item : String; Value : out Long_Long_Integer; Ok : out Boolean);
   procedure Exponent_Value
     (Item : String; Value : out Long_Long_Integer; Ok : out Boolean)
   is
      First : Positive := Item'First;
      Mag   : Long_Long_Integer := 0;
   begin
      Value := 0;
      Ok := False;
      if Item'Length > 0 and then Item (First) in '+' | '-' then
         First := First + 1;
      end if;
      if First > Item'Last then
         return;
      end if;
      for C of Item (First .. Item'Last) loop
         if C not in '0' .. '9' then
            return;
         end if;
         Mag := Mag * 10 + Character'Pos (C) - Character'Pos ('0');
         if Mag > 2**31 then
            return;
         end if;
      end loop;
      Value := (if Item (Item'First) = '-' then -Mag else Mag);
      Ok := Value in -2**31 .. 2**31 - 1;
   end Exponent_Value;

   --  Adds one token to Exps. Failed is set with the result in Fail.
   procedure Add_Token
     (Token  : String;
      Exps   : in out Exponent_Array;
      Failed : out Boolean;
      Fail   : out Dimension_Results.Result);
   procedure Add_Token
     (Token  : String;
      Exps   : in out Exponent_Array;
      Failed : out Boolean;
      Fail   : out Dimension_Results.Result)
   is
      Caret : Natural := 0;
      Found : Boolean := False;
      Exp   : Long_Long_Integer := 1;
   begin
      Failed := True;
      Fail := Bad_Text;
      for K in Token'Range when Caret = 0 and then Token (K) = '^' loop
         Caret := K;
      end loop;
      if Caret /= 0 then
         Exponent_Value (Token (Caret + 1 .. Token'Last), Exp, Found);
         if not Found then
            return;
         end if;
      end if;
      declare
         Name : constant String :=
           (if Caret = 0 then Token else Token (Token'First .. Caret - 1));
      begin
         for I in Exps'Range loop
            if Name = Symbol_Image (I) or else (I = 4 and then Name = "Theta")
            then
               if Long_Long_Integer (Exps (I)) + Exp not in -2**31 .. 2**31 - 1
               then
                  Fail := (False, Too_Large);
                  return;
               end if;
               Exps (I) := Integer (Long_Long_Integer (Exps (I)) + Exp);
               Failed := False;
               return;
            end if;
         end loop;
      end;
   end Add_Token;

   function Parse_Dimension (Item : String) return Dimension_Results.Result is
      Exps   : Exponent_Array := [others => 0];
      Start  : Positive := Item'First;
      Count  : Natural := 0;
      One    : Boolean := False;
      Failed : Boolean;
      Fail   : Dimension_Results.Result;

      --  Handles Item (Start .. Stop) when it is not empty.
      procedure Token (Stop : Natural);
      procedure Token (Stop : Natural) is
      begin
         if Stop >= Start and then not Failed then
            Count := Count + 1;
            if One then
               Failed := True;
               Fail := Bad_Text;
            elsif Count = 1 and then Item (Start .. Stop) = "1" then
               One := True;
            else
               Add_Token (Item (Start .. Stop), Exps, Failed, Fail);
            end if;
         end if;
      end Token;

      K : Natural := Item'First;
   begin
      Failed := False;
      Fail := Bad_Text;
      while K <= Item'Last loop
         if Item (K) in ' ' | '*' then
            Token (K - 1);
            Start := K + 1;
         elsif Item (K) = Character'Val (16#C2#)
           and then K < Item'Last
           and then Item (K + 1) = Character'Val (16#B7#)
         then
            Token (K - 1);
            K := K + 1;
            Start := K + 1;
         end if;
         K := K + 1;
      end loop;
      Token (Item'Last);
      if Failed then
         return Fail;
      elsif Count = 0 then
         return Bad_Text;
      end if;
      return (True, To_Dimension (Exps));
   end Parse_Dimension;
end Ricemath_Dimensional.Notation;
