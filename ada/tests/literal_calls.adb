--  Plain calls with unqualified real literals still compile and keep their
--  results after the measured overloads were added.

with Ada.Command_Line;
with Ada.Text_IO;
with Ricemath_Dimensional.Convection;
with Ricemath_Dimensional.Flow;
with Ricemath_Dimensional.Forces;
with Ricemath_Dimensional.Heat;
with Ricemath_Dimensional.Mass_Transfer;

procedure Literal_Calls is

   package C is new Ricemath_Dimensional.Convection (Long_Float);
   package Fl is new Ricemath_Dimensional.Flow (Long_Float);
   package Fo is new Ricemath_Dimensional.Forces (Long_Float);
   package H is new Ricemath_Dimensional.Heat (Long_Float);
   package MT is new Ricemath_Dimensional.Mass_Transfer (Long_Float);

   Failures : Natural := 0;

   procedure Check (Condition : Boolean; What : String) is
   begin
      if not Condition then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAIL: " & What);
      end if;
   end Check;

begin
   --  Each call has only literals, with no qualification of the type.
   Check (Fl.Mach (3.0, 2.0).Ok and then Fl.Mach (3.0, 2.0).Value = 1.5,
          "mach");
   Check (not Fl.Mach (-1.0, 2.0).Ok, "mach error");
   Check (Fl.Reynolds (1_000.0, 2.0, 0.1, 0.001).Ok, "reynolds");
   Check (Fl.Euler (3.0, 1.0, 2.0).Ok, "euler");
   Check (Fo.Knudsen (3.0, 2.0).Ok and then Fo.Knudsen (3.0, 2.0).Value = 1.5,
          "knudsen");
   Check (Fo.Weber (1_000.0, 2.0, 0.1, 0.07).Ok, "weber");
   Check (not Fo.Weber (-1.0, 2.0, 0.1, 0.07).Ok, "weber error");
   Check (H.Prandtl (4_000.0, 0.001, 0.6).Ok, "prandtl");
   Check (H.Nusselt (10.0, 0.1, 0.6).Ok, "nusselt");
   Check (MT.Schmidt (3.0, 2.0).Ok and then MT.Schmidt (3.0, 2.0).Value = 1.5,
          "schmidt");
   Check (MT.Lewis (3.0, 2.0).Ok and then MT.Lewis (3.0, 2.0).Value = 1.5,
          "lewis");
   Check (C.Grashof (9.8, 0.001, 5.0, 1.0, 1.0E-6).Ok, "grashof");
   Check
     (C.Eckert (2.0, 2.0, 1.0).Ok
      and then C.Eckert (2.0, 2.0, 1.0).Value = 2.0,
      "eckert");
   Check (not C.Eckert (2.0, 2.0, 0.0).Ok, "eckert error");

   if Failures = 0 then
      Ada.Text_IO.Put_Line ("PASS: literal calls");
   else
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Literal_Calls;
