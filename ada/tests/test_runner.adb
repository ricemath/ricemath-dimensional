with Ada.Command_Line;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Fixture_Tests;
with Flow_Force_Tests;
with Ricemath_Dimensional;

procedure Test_Runner is

   use Ricemath_Dimensional;
   use type AUnit.Status;

   function Float_Finite is new Is_Finite (Float);
   function Long_Finite is new Is_Finite (Long_Float);

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Case_Type);

   overriding
   function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Dimensional base");
   end Name;

   --  The version in the crate equals the version of Cargo.toml (the tests
   --  run in the folder ada/).
   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../Cargo.toml");
      while not Found and then not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 10 and then Line (1 .. 10) = "version = " then
               Found := True;
               AUnit.Assertions.Assert
                 ("""" & Version & """" = Line (11 .. Line'Last),
                  "Version differs from Cargo.toml");
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      AUnit.Assertions.Assert (Found, "no version line in Cargo.toml");
   end Test_Version;

   --  The texts of src/error.rs, Display of each variant.
   procedure Test_Messages (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert
        (Message (Invalid ("rho", "must be finite and greater than 0"))
         = "invalid input rho: must be finite and greater than 0",
         "InvalidInput text");
      AUnit.Assertions.Assert
        (Message
           (No_Value_Error
              ("an exact result does not fit in its integer type"))
         = "no value: an exact result does not fit in its integer type",
         "NoValue text");
   end Test_Messages;

   --  Error fields retain empty text and the maximum supported length.
   procedure Test_Text_Bounds (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Full   : constant String (1 .. Max_Text) := [others => 'x'];
      Offset : constant String (10 .. 12) := "rho";
   begin
      AUnit.Assertions.Assert
        (Message (Invalid ("", "")) = "invalid input : ", "empty invalid");
      AUnit.Assertions.Assert
        (Message (No_Value_Error ("")) = "no value: ", "empty no value");
      AUnit.Assertions.Assert
        (Message (Invalid (Offset, Full)) = "invalid input rho: " & Full,
         "maximum reason and offset name");
      AUnit.Assertions.Assert
        (Message (No_Value_Error (Full)) = "no value: " & Full,
         "maximum no value reason");
   end Test_Text_Bounds;

   --  The constants of src/dimension.rs, src/matrix.rs, src/rational.rs.
   pragma
     Warnings
       (Off,
        "condition is always True",
        Reason => "the test compares constants on purpose");
   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert (Base_Count = 7, "Base_Count");
      AUnit.Assertions.Assert
        (Max_Variables = 16 and then Max_Exponent = 16, "matrix limits");
      AUnit.Assertions.Assert
        (Base_Symbols
         = ["M",
            "L",
            "T",
            "I",
            [1 => Wide_Wide_Character'Val (16#398#)],
            "N",
            "J"],
         "base symbols");
      declare
         type Dimensions is array (Positive range <>) of Dimension;
         Actual   : constant Dimensions :=
           [Dimensionless,
            Mass,
            Length,
            Time,
            Current,
            Temperature,
            Amount,
            Luminous_Intensity,
            Area,
            Volume,
            Frequency,
            Speed,
            Acceleration,
            Force,
            Pressure,
            Energy,
            Power,
            Density,
            Dynamic_Viscosity,
            Diffusivity,
            Surface_Tension,
            Specific_Heat,
            Thermal_Conductivity,
            Heat_Transfer_Coefficient,
            Expansion_Coefficient];
         Expected : constant Dimensions :=
           [(0, 0, 0, 0, 0, 0, 0),
            (1, 0, 0, 0, 0, 0, 0),
            (0, 1, 0, 0, 0, 0, 0),
            (0, 0, 1, 0, 0, 0, 0),
            (0, 0, 0, 1, 0, 0, 0),
            (0, 0, 0, 0, 1, 0, 0),
            (0, 0, 0, 0, 0, 1, 0),
            (0, 0, 0, 0, 0, 0, 1),
            (0, 2, 0, 0, 0, 0, 0),
            (0, 3, 0, 0, 0, 0, 0),
            (0, 0, -1, 0, 0, 0, 0),
            (0, 1, -1, 0, 0, 0, 0),
            (0, 1, -2, 0, 0, 0, 0),
            (1, 1, -2, 0, 0, 0, 0),
            (1, -1, -2, 0, 0, 0, 0),
            (1, 2, -2, 0, 0, 0, 0),
            (1, 2, -3, 0, 0, 0, 0),
            (1, -3, 0, 0, 0, 0, 0),
            (1, -1, -1, 0, 0, 0, 0),
            (0, 2, -1, 0, 0, 0, 0),
            (1, 0, -2, 0, 0, 0, 0),
            (0, 2, -2, 0, -1, 0, 0),
            (1, 1, -3, 0, -1, 0, 0),
            (1, 0, -3, 0, -1, 0, 0),
            (0, 0, 0, 0, -1, 0, 0)];
      begin
         AUnit.Assertions.Assert (Actual = Expected, "dimension constants");
      end;
      AUnit.Assertions.Assert
        (Rational_Zero = (0, 1) and then Rational_One = (1, 1), "Rational");
   end Test_Constants;
   pragma Warnings (On, "condition is always True");

   --  The same checks hold for both float types.
   procedure Test_Both_Floats (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert
        (Float_Finite (Float'Last) and then Long_Finite (Long_Float'Last),
         "largest value");
   end Test_Both_Floats;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
      Register_Routine
        (T,
         Test_Messages'Unrestricted_Access,
         "Error texts equal the Rust text");
      Register_Routine
        (T,
         Test_Constants'Unrestricted_Access,
         "Constants equal the Rust values");
      Register_Routine
        (T,
         Test_Both_Floats'Unrestricted_Access,
         "Float and Long_Float instances");
      Register_Routine
        (T, Test_Text_Bounds'Unrestricted_Access, "Error text boundaries");
   end Register_Tests;

   Case_Instance : aliased Case_Type;
   Fixture_Case  : aliased Fixture_Tests.Case_Type;

   Flow_Force_Case : aliased Flow_Force_Tests.Case_Type;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Case_Instance'Unrestricted_Access);
      Result.Add_Test (Fixture_Case'Unrestricted_Access);
      Result.Add_Test (Flow_Force_Case'Unrestricted_Access);
      return Result;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) = AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Success);
   else
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
