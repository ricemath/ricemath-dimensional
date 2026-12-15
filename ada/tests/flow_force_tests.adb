with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Interfaces;
with Ricemath_Dimensional.Float_Ops;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Dimensional.Flow;
with Ricemath_Dimensional.Forces;

package body Flow_Force_Tests is
   use AUnit.Assertions;
   use Ricemath_Dimensional;
   use Ada.Strings.Unbounded;
   overriding
   function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Flow and forces");
   end Name;

   generic
      type Real is digits <>;
      type Bits is mod <>;
   package Checks is
      procedure Run;
   end Checks;
   package body Checks is
      package Ops is new Ricemath_Dimensional.Float_Ops (Real, Bits);
      package F is new Ricemath_Dimensional.Flow (Real);
      package G is new Ricemath_Dimensional.Forces (Real);
      Selected : Positive := 1;
      function R (X : Long_Float) return Real
      is (Real (X));
      function Convert
        (Ok : Boolean; V : Real; E : Error) return Fixture_Replay.Outcome is
      begin
         if Ok then
            return (Fixture_Replay.Value, Long_Float (V));
         elsif E.Kind = Invalid_Input then
            return
              (Fixture_Replay.Invalid_Input,
               To_Unbounded_String (Image (E.Name)));
         else
            return (Kind => Fixture_Replay.No_Value);
         end if;
      end Convert;
      function Outcome (X : F.Result) return Fixture_Replay.Outcome
      is (if X.Ok
          then Convert (True, X.Value, Invalid ("", ""))
          else Convert (False, 0.0, X.Fault));
      function Outcome (X : G.Result) return Fixture_Replay.Outcome
      is (if X.Ok
          then Convert (True, X.Value, Invalid ("", ""))
          else Convert (False, 0.0, X.Fault));
      function Eval
        (Args : Fixture_Replay.Float_Array) return Fixture_Replay.Outcome
      is
         A : array (1 .. 5) of Real := [others => 1.0];
      begin
         for I in Args'Range loop
            A (I) := Real (Args (I));
         end loop;
         case Selected is
            when 1      =>
               return Outcome (F.Reynolds (A (1), A (2), A (3), A (4)));

            when 2      =>
               return Outcome (F.Reynolds_Kinematic (A (1), A (2), A (3)));

            when 3      =>
               return Outcome (F.Mach (A (1), A (2)));

            when 4      =>
               return Outcome (F.Froude (A (1), A (2), A (3)));

            when 5      =>
               return Outcome (F.Euler (A (1), A (2), A (3)));

            when 6      =>
               return Outcome (G.Strouhal (A (1), A (2), A (3)));

            when 7      =>
               return Outcome (G.Knudsen (A (1), A (2)));

            when 8      =>
               return Outcome (G.Weber (A (1), A (2), A (3), A (4)));

            when 9      =>
               return Outcome (G.Capillary (A (1), A (2), A (3)));

            when 10     =>
               return Outcome (G.Bond (A (1), A (2), A (3), A (4)));

            when 11     =>
               return
                 Outcome (G.Archimedes (A (1), A (2), A (3), A (4), A (5)));

            when 12     =>
               return Outcome (G.Galilei (A (1), A (2), A (3)));

            when 13     =>
               return Outcome (G.Morton (A (1), A (2), A (3), A (4), A (5)));

            when 14     =>
               return Outcome (G.Ohnesorge (A (1), A (2), A (3), A (4)));

            when 15     =>
               return Outcome (G.Dean (A (1), A (2), A (3), A (4), A (5)));

            when 16     =>
               return Outcome (G.Rossby (A (1), A (2), A (3)));

            when 17     =>
               return Outcome (G.Ekman (A (1), A (2), A (3)));

            when 18     =>
               return Outcome (G.Cauchy (A (1), A (2), A (3)));

            when 19     =>
               return Outcome (G.Stokes_Number (A (1), A (2), A (3)));

            when others =>
               return Outcome (G.Hartmann (A (1), A (2), A (3), A (4)));
         end case;
      end Eval;
      --  Given the Rust property cases, when evaluated, then identities hold.
      procedure Flow_Properties is
         Re    : constant Real :=
           F.Reynolds (R (998.2), R (1.5), R (0.05), R (1.002E-3)).Value;
         Re_Nu : constant Real :=
           F.Reynolds_Kinematic (R (1.5), R (0.05), R (1.002E-3) / R (998.2))
             .Value;
         Fr    : constant Real := F.Froude (2.0, R (9.80665), R (0.5)).Value;
         Re2   : constant Real :=
           F.Reynolds (R (1.2), 3.0, R (0.7), R (1.8E-5)).Value;
         Eu    : constant Real := F.Euler (150.0, R (1.2), 3.0).Value;
      begin
         Assert
           (abs (Re - Re_Nu) <= 8.0 * Real'Model_Epsilon * abs Re,
            "dynamic and kinematic Reynolds");
         Assert
           (abs (Fr * Fr - 4.0 / (R (9.80665) * R (0.5)))
            <= 8.0 * Real'Model_Epsilon * Fr * Fr,
            "Froude square");
         Assert
           (F.Reynolds (R (1.2), 6.0, R (0.7), R (1.8E-5)).Value = 2.0 * Re2,
            "Re speed scaling");
         Assert
           (F.Euler (150.0, R (1.2), 6.0).Value = Eu * 0.25,
            "Euler speed scaling");
         Assert
           (F.Mach (170.0, 340.0).Value = 0.5
            and then F.Euler (-8.0, 2.0, 2.0).Value = -1.0,
            "exact signs");
         Assert
           (F.Mach (0.0, 340.0).Value = 0.0
            and then F.Euler (0.0, 1.0, 2.0).Value = 0.0
            and then F.Reynolds (1.0, 0.0, 1.0, 1.0).Value = 0.0,
            "flow zeros");
      end Flow_Properties;
      procedure Force_Properties is
         Sr : constant Real := G.Strouhal (3.0, R (0.7), R (1.3)).Value;
         Kn : constant Real := G.Knudsen (R (0.3), R (0.7)).Value;
         We : constant Real := G.Weber (R (1.2), 3.0, R (0.7), R (0.9)).Value;
         Bo : constant Real := G.Bond (R (1.2), 3.0, R (0.7), R (0.9)).Value;
      begin
         Assert
           (G.Strouhal (3.0, R (1.4), R (1.3)).Value = 2.0 * Sr,
            "Strouhal length");
         Assert
           (G.Knudsen (R (0.3), R (1.4)).Value = 0.5 * Kn, "Knudsen length");
         Assert
           (G.Weber (R (1.2), 3.0, R (1.4), R (0.9)).Value = 2.0 * We,
            "Weber length");
         Assert
           (G.Bond (R (1.2), 3.0, R (1.4), R (0.9)).Value = 4.0 * Bo,
            "Bond length");
         Assert
           (Bo > 0.0
            and then G.Bond (-R (1.2), 3.0, R (0.7), R (0.9)).Value = -Bo,
            "Bond sign");
         Assert
           (G.Strouhal (0.0, 1.0, 2.0).Value = 0.0
            and then G.Weber (1.0, 0.0, 2.0, 3.0).Value = 0.0
            and then G.Capillary (1.0, 0.0, 2.0).Value = 0.0
            and then G.Bond (0.0, 1.0, 2.0, 3.0).Value = 0.0,
            "force zeros");
      end Force_Properties;
      procedure Extension_Properties is
         V    : constant Real := R (1.3);
         Freq : constant Real := R (0.7);
         L    : constant Real := R (2.1);
         Ro   : constant Real := G.Rossby (V, Freq, L).Value;
         Ek   : constant Real := G.Ekman (R (0.3), Freq, L).Value;
      begin
         Assert (G.Galilei (1.0, 4.0, 1.0).Value = 64.0, "Galilei cubic");
         Assert
           (G.Archimedes (1.0, 0.0, 1.0, 1.0, 1.0).Value = 0.0
            and then G.Morton (1.0, 0.0, 1.0, 1.0, 1.0).Value = 0.0
            and then G.Ohnesorge (0.0, 1.0, 1.0, 1.0).Value = 0.0
            and then G.Dean (1.0, 0.0, 1.0, 1.0, 1.0).Value = 0.0,
            "extension zeros");
         Assert
           (G.Archimedes (1.0, -1.0, 1.0, 1.0, 1.0).Value < 0.0
            and then G.Morton (1.0, 1.0, -1.0, 1.0, 1.0).Value < 0.0,
            "density sign");
         Assert
           (G.Rossby (0.0, 1.0, 1.0).Value = 0.0
            and then G.Ekman (0.0, 1.0, 1.0).Value = 0.0
            and then G.Cauchy (1.0, 0.0, 1.0).Value = 0.0
            and then G.Stokes_Number (0.0, 1.0, 1.0).Value = 0.0
            and then G.Hartmann (0.0, 1.0, 1.0, 1.0).Value = 0.0,
            "rotation zeros");
         Assert
           (G.Hartmann (1.0, 2.0, 1.0, 1.0).Value = 2.0
            and then G.Hartmann (1.0, 1.0, 4.0, 1.0).Value = 2.0,
            "Hartmann scaling");
         Assert
           (abs (Ro - G.Ekman (V * L, Freq, L).Value) <= R (1.0E-5) * Ro,
            "Rossby Ekman identity");
         Assert
           (G.Rossby (2.0 * V, Freq, L).Value = 2.0 * Ro
            and then G.Ekman (R (0.3), Freq, 2.0 * L).Value = 0.25 * Ek,
            "rotation scaling");
      end Extension_Properties;
      procedure Zero_Bits is
         use type Bits;
      begin
         Assert
           (Ops.To_Bits (F.Reynolds (1.0, 0.0, 1.0, 1.0).Value) = 0
            and then Ops.To_Bits (F.Mach (0.0, 340.0).Value) = 0
            and then Ops.To_Bits (F.Euler (0.0, 1.0, 2.0).Value) = 0,
            "flow zero bits");
         Assert
           (Ops.To_Bits (F.Euler (-0.0, 1.0, 2.0).Value) = Ops.To_Bits (-0.0),
            "pressure negative zero bits");
         Assert
           (Ops.To_Bits (G.Strouhal (0.0, 1.0, 2.0).Value) = 0
            and then Ops.To_Bits (G.Weber (1.0, 0.0, 2.0, 3.0).Value) = 0
            and then Ops.To_Bits (G.Capillary (1.0, 0.0, 2.0).Value) = 0
            and then Ops.To_Bits (G.Bond (0.0, 1.0, 2.0, 3.0).Value) = 0,
            "force zero bits");
      end Zero_Bits;
      procedure Error_Order is
         Nan : constant Real :=
           Real (Fixture_Reader.Parse_Float ("nan").Value);
         Inf : constant Real :=
           Real (Fixture_Reader.Parse_Float ("inf").Value);
      begin
         Assert
           (F.Reynolds (Nan, -1.0, 0.0, 0.0).Fault
            = Invalid ("rho", "must be finite and greater than 0"),
            "rho first");
         Assert
           (F.Reynolds (1.0, -1.0, 0.0, 0.0).Fault
            = Invalid ("v", "must be finite and not negative"),
            "v first");
         Assert
           (F.Reynolds (1.0, 0.0, 0.0, 0.0).Fault
            = Invalid ("l", "must be finite and greater than 0"),
            "l first");
         Assert
           (F.Reynolds (1.0, 0.0, 1.0, 0.0).Fault
            = Invalid ("mu", "must be finite and greater than 0"),
            "mu after zero");
         Assert
           (F.Reynolds_Kinematic (1.0, 1.0, Inf).Fault
            = Invalid ("nu", "must be finite and greater than 0"),
            "nu infinity");
         Assert
           (F.Mach (1.0, -0.0).Fault
            = Invalid ("c", "must be finite and greater than 0"),
            "negative zero");
         Assert
           (F.Froude (1.0, 1.0, Nan).Fault
            = Invalid ("l", "must be finite and greater than 0"),
            "length NaN");
         Assert
           (F.Euler (Inf, 1.0, 1.0).Fault = Invalid ("dp", "must be finite"),
            "pressure infinity");
         Assert
           (F.Euler (1.0, 1.0, 0.0).Fault
            = Invalid ("v", "must be finite and greater than 0"),
            "Euler zero");
         Assert
           (F.Reynolds (Real'Last, Real'Last, 1.0, 1.0).Fault
            = No_Value_Error ("the result is not a finite value of the type"),
            "overflow error text");
      end Error_Order;
      procedure Replay_File (Path : String; First, Last : Positive) is
         Data   : constant Fixture_Reader.Parse_Result :=
           Fixture_Reader.Read (Path);
         Counts : constant array (1 .. 10, 1 .. 3) of Natural :=
           [[33, 16, 17],
            [25, 12, 13],
            [20, 7, 13],
            [28, 11, 13],
            [28, 11, 17],
            [25, 12, 13],
            [20, 8, 12],
            [33, 16, 15],
            [25, 12, 13],
            [33, 16, 12]];
         function Function_Name (I : Positive) return String
         is (case I is
               when 1      => "reynolds",
               when 2      => "reynolds_kinematic",
               when 3      => "mach",
               when 4      => "froude",
               when 5      => "euler",
               when 6      => "strouhal",
               when 7      => "knudsen",
               when 8      => "weber",
               when 9      => "capillary",
               when 10     => "bond",
               when 11     => "archimedes",
               when 12     => "galilei",
               when 13     => "morton",
               when 14     => "ohnesorge",
               when 15     => "dean",
               when 16     => "rossby",
               when 17     => "ekman",
               when 18     => "cauchy",
               when 19     => "stokes_number",
               when others => "hartmann");
      begin
         Assert (Data.Ok, "read " & Path);
         for I in First .. Last loop
            Selected := I;
            declare
               Report : constant Fixture_Replay.Report :=
                 Fixture_Replay.Replay
                   (Data.Data,
                    Function_Name (I),
                    Long_Float (Real'Model_Epsilon),
                    Long_Float (Real'Model_Small),
                    Eval'Unrestricted_Access);
               X      : Natural := (if I <= 10 then Counts (I, 3) else 2);
            begin
               if Real'Size = 32 then
                  if I = 4 then
                     X := 17;
                  elsif I = 8 then
                     X := 17;
                  elsif I = 10 then
                     X := 0;
                  end if;
               end if;
               Assert
                 (Report.Failures = 0,
                  Function_Name (I) & ": " & To_String (Report.First));
               Assert
                 (Report.Rows = (if I <= 10 then Counts (I, 1) else 8),
                  Function_Name (I) & " row count");
               Assert
                 (Report.X_Rows >= X, Function_Name (I) & " route X count");
               if I <= 10 then
                  Assert (Report.Error_Rows = Counts (I, 2), "error count");
               end if;
            end;
         end loop;
      end Replay_File;
      Suffix   : constant String :=
        (if Real'Size = 32 then "_f32.tsv" else ".tsv");
      procedure Run is
      begin
         Flow_Properties;
         Force_Properties;
         Extension_Properties;
         Error_Order;
         Zero_Bits;
         Replay_File ("../tests/fixtures/values" & Suffix, 1, 10);
         Replay_File ("../tests/data/forces2" & Suffix, 11, 15);
         Replay_File ("../tests/data/forces3" & Suffix, 16, 20);
      end Run;
   end Checks;
   package Long_Check is new Checks (Long_Float, Interfaces.Unsigned_64);
   package Short_Check is new Checks (Float, Interfaces.Unsigned_32);
   --  Given every fixture row, when replayed, then O, X, P and errors pass.
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Long_Check.Run;
      Short_Check.Run;
   end Test_Replay;
   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T,
         Test_Replay'Unrestricted_Access,
         "Given flow and force fixtures, when replayed, then both types pass");
   end Register_Tests;
end Flow_Force_Tests;
