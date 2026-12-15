with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Ricemath_Dimensional.Flow;
with Ricemath_Dimensional.Matrix;

package body Doc_Example is

   package Flow is new Ricemath_Dimensional.Flow (Long_Float);

   procedure Run is
      use Ricemath_Dimensional;
      --  doc-begin
      Good : constant Flow.Result := Flow.Reynolds (1_000.0, 2.0, 0.1, 0.001);
      Bad  : constant Flow.Result := Flow.Reynolds (-1.0, 2.0, 0.1, 0.001);
      Vars : constant Matrix.Dimension_Array :=
        [Density, Speed, Length, Dynamic_Viscosity];
      Rank : constant Matrix.Natural_Results.Result := Matrix.Rank (Vars);
      --  doc-end
   begin
      --  doc-begin
      if Good.Ok then
         Ada.Text_IO.Put ("Re = ");
         Ada.Long_Float_Text_IO.Put (Good.Value, Fore => 1, Aft => 1, Exp => 0);
         Ada.Text_IO.New_Line;
      end if;
      if not Bad.Ok then
         Ada.Text_IO.Put_Line (Message (Bad.Fault));
      end if;
      if Rank.Ok then
         Ada.Text_IO.Put_Line ("rank =" & Natural'Image (Rank.Value));
      end if;
      --  doc-end
   end Run;

end Doc_Example;
