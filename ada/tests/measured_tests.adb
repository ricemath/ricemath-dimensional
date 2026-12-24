--  Tests of the measured overloads (Std_Dev, gradient, notes). The dispatch
--  functions are generated from the overloads of the library; the expected
--  numbers are read from tests/data/uncertain_reference.tsv.

with Ada.Command_Line;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Dimensional.Convection;
with Ricemath_Dimensional.Flow;
with Ricemath_Dimensional.Forces;
with Ricemath_Dimensional.Heat;
with Ricemath_Dimensional.Mass_Transfer;

procedure Measured_Tests is

   package C is new Ricemath_Dimensional.Convection (Long_Float);
   package Fl is new Ricemath_Dimensional.Flow (Long_Float);
   package Fo is new Ricemath_Dimensional.Forces (Long_Float);
   package H is new Ricemath_Dimensional.Heat (Long_Float);
   package MT is new Ricemath_Dimensional.Mass_Transfer (Long_Float);

   Max : constant := 8;
   type Vector is array (1 .. Max) of Long_Float;

   --  The same result for every instance.
   type Outcome is record
      Ok       : Boolean := False;
      Value    : Long_Float := 0.0;
      Std      : Long_Float := 0.0;
      Count    : Natural := 0;
      Gradient : Vector := [others => 0.0];
      Note     : String (1 .. 160) := [others => ' '];
      Fault    : String (1 .. 160) := [others => ' '];
   end record;

   Failures : Natural := 0;

   procedure Check (Condition : Boolean; What : String) is
   begin
      if not Condition then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAIL: " & What);
      end if;
   end Check;

   function Pad (S : String) return String is
      R : String (1 .. 160) := [others => ' '];
   begin
      R (1 .. Natural'Min (S'Length, 160)) :=
        S (S'First .. S'First + Natural'Min (S'Length, 160) - 1);
      return R;
   end Pad;

   function Has (Text, Part : String) return Boolean
   is (Ada.Strings.Fixed.Index (Text, Part) > 0);

   --  Conversions of the results of each instance.
   generic
      type Res (<>) is private;
      with function Is_Ok (R : Res) return Boolean;
      with function Val (R : Res) return Long_Float;
      with function Message (R : Res) return String;
   function Plain_Conv (R : Res) return Outcome;
   function Plain_Conv (R : Res) return Outcome is
      O : Outcome;
   begin
      O.Ok := Is_Ok (R);
      if O.Ok then
         O.Value := Val (R);
      else
         O.Fault := Pad (Message (R));
      end if;
      return O;
   end Plain_Conv;

   function Ok_C (R : C.Result) return Boolean is (R.Ok);
   function Val_C (R : C.Result) return Long_Float is (R.Value);
   function Msg_C (R : C.Result) return String
   is (Ricemath_Dimensional.Message (R.Fault));
   function Conv is new Plain_Conv (C.Result, Ok_C, Val_C, Msg_C);

   function Ok_Fl (R : Fl.Result) return Boolean is (R.Ok);
   function Val_Fl (R : Fl.Result) return Long_Float is (R.Value);
   function Msg_Fl (R : Fl.Result) return String
   is (Ricemath_Dimensional.Message (R.Fault));
   function Conv is new Plain_Conv (Fl.Result, Ok_Fl, Val_Fl, Msg_Fl);

   function Ok_Fo (R : Fo.Result) return Boolean is (R.Ok);
   function Val_Fo (R : Fo.Result) return Long_Float is (R.Value);
   function Msg_Fo (R : Fo.Result) return String
   is (Ricemath_Dimensional.Message (R.Fault));
   function Conv is new Plain_Conv (Fo.Result, Ok_Fo, Val_Fo, Msg_Fo);

   function Ok_H (R : H.Result) return Boolean is (R.Ok);
   function Val_H (R : H.Result) return Long_Float is (R.Value);
   function Msg_H (R : H.Result) return String
   is (Ricemath_Dimensional.Message (R.Fault));
   function Conv is new Plain_Conv (H.Result, Ok_H, Val_H, Msg_H);

   function Ok_MT (R : MT.Result) return Boolean is (R.Ok);
   function Val_MT (R : MT.Result) return Long_Float is (R.Value);
   function Msg_MT (R : MT.Result) return String
   is (Ricemath_Dimensional.Message (R.Fault));
   function Conv is new Plain_Conv (MT.Result, Ok_MT, Val_MT, Msg_MT);

   generic
      type Res (<>) is private;
      with function Is_Ok (R : Res) return Boolean;
      with function Val (R : Res) return Long_Float;
      with function Dev (R : Res) return Long_Float;
      with function Count (R : Res) return Natural;
      with function Slope (R : Res; I : Positive) return Long_Float;
      with function Note (R : Res) return String;
      with function Message (R : Res) return String;
   function Measured_Conv (R : Res) return Outcome;
   function Measured_Conv (R : Res) return Outcome is
      O : Outcome;
   begin
      O.Ok := Is_Ok (R);
      if O.Ok then
         O.Value := Val (R);
         O.Std := Dev (R);
         O.Count := Count (R);
         for I in 1 .. O.Count loop
            O.Gradient (I) := Slope (R, I);
         end loop;
         O.Note := Pad (Note (R));
      else
         O.Fault := Pad (Message (R));
      end if;
      return O;
   end Measured_Conv;

   function Ok_C (R : C.Measured_Result) return Boolean is (R.Ok);
   function Val_C (R : C.Measured_Result) return Long_Float is (R.Value);
   function Dev_C (R : C.Measured_Result) return Long_Float is (R.Std_Dev);
   function Cnt_C (R : C.Measured_Result) return Natural is (R.Count);
   function Slp_C (R : C.Measured_Result; I : Positive) return Long_Float
   is (R.Gradient (I));
   function Note_C (R : C.Measured_Result) return String
   is (C.Image (R.Output));
   function Msg_C (R : C.Measured_Result) return String
   is (Ricemath_Dimensional.Message (R.Fault));
   function Conv is new
     Measured_Conv
       (C.Measured_Result, Ok_C, Val_C, Dev_C, Cnt_C, Slp_C, Note_C, Msg_C);

   function Ok_Fl (R : Fl.Measured_Result) return Boolean is (R.Ok);
   function Val_Fl (R : Fl.Measured_Result) return Long_Float is (R.Value);
   function Dev_Fl (R : Fl.Measured_Result) return Long_Float is (R.Std_Dev);
   function Cnt_Fl (R : Fl.Measured_Result) return Natural is (R.Count);
   function Slp_Fl (R : Fl.Measured_Result; I : Positive) return Long_Float
   is (R.Gradient (I));
   function Note_Fl (R : Fl.Measured_Result) return String
   is (Fl.Arithmetic.Image (R.Output));
   function Msg_Fl (R : Fl.Measured_Result) return String
   is (Ricemath_Dimensional.Message (R.Fault));
   function Conv is new
     Measured_Conv
       (Fl.Measured_Result,
        Ok_Fl,
        Val_Fl,
        Dev_Fl,
        Cnt_Fl,
        Slp_Fl,
        Note_Fl,
        Msg_Fl);

   function Ok_Fo (R : Fo.Measured_Result) return Boolean is (R.Ok);
   function Val_Fo (R : Fo.Measured_Result) return Long_Float is (R.Value);
   function Dev_Fo (R : Fo.Measured_Result) return Long_Float is (R.Std_Dev);
   function Cnt_Fo (R : Fo.Measured_Result) return Natural is (R.Count);
   function Slp_Fo (R : Fo.Measured_Result; I : Positive) return Long_Float
   is (R.Gradient (I));
   function Note_Fo (R : Fo.Measured_Result) return String
   is (Fo.Arithmetic.Image (R.Output));
   function Msg_Fo (R : Fo.Measured_Result) return String
   is (Ricemath_Dimensional.Message (R.Fault));
   function Conv is new
     Measured_Conv
       (Fo.Measured_Result,
        Ok_Fo,
        Val_Fo,
        Dev_Fo,
        Cnt_Fo,
        Slp_Fo,
        Note_Fo,
        Msg_Fo);

   function Ok_H (R : H.Measured_Result) return Boolean is (R.Ok);
   function Val_H (R : H.Measured_Result) return Long_Float is (R.Value);
   function Dev_H (R : H.Measured_Result) return Long_Float is (R.Std_Dev);
   function Cnt_H (R : H.Measured_Result) return Natural is (R.Count);
   function Slp_H (R : H.Measured_Result; I : Positive) return Long_Float
   is (R.Gradient (I));
   function Note_H (R : H.Measured_Result) return String
   is (H.Arithmetic.Image (R.Output));
   function Msg_H (R : H.Measured_Result) return String
   is (Ricemath_Dimensional.Message (R.Fault));
   function Conv is new
     Measured_Conv
       (H.Measured_Result, Ok_H, Val_H, Dev_H, Cnt_H, Slp_H, Note_H, Msg_H);

   function Ok_MT (R : MT.Measured_Result) return Boolean is (R.Ok);
   function Val_MT (R : MT.Measured_Result) return Long_Float is (R.Value);
   function Dev_MT (R : MT.Measured_Result) return Long_Float is (R.Std_Dev);
   function Cnt_MT (R : MT.Measured_Result) return Natural is (R.Count);
   function Slp_MT (R : MT.Measured_Result; I : Positive) return Long_Float
   is (R.Gradient (I));
   function Note_MT (R : MT.Measured_Result) return String
   is (MT.Arithmetic.Image (R.Output));
   function Msg_MT (R : MT.Measured_Result) return String
   is (Ricemath_Dimensional.Message (R.Fault));
   function Conv is new
     Measured_Conv
       (MT.Measured_Result,
        Ok_MT,
        Val_MT,
        Dev_MT,
        Cnt_MT,
        Slp_MT,
        Note_MT,
        Msg_MT);

   --  A correlation matrix with R in every off-diagonal place.
   function Corr_C (R : Long_Float) return C.Correlation_Matrix is
      M : C.Correlation_Matrix := [others => [others => R]];
   begin
      for I in 1 .. Max loop
         M (I, I) := 1.0;
      end loop;
      return M;
   end Corr_C;
   function Corr_Fl (R : Long_Float) return Fl.Correlation_Matrix is
      M : Fl.Correlation_Matrix := [others => [others => R]];
   begin
      for I in 1 .. Max loop
         M (I, I) := 1.0;
      end loop;
      return M;
   end Corr_Fl;
   function Corr_Fo (R : Long_Float) return Fo.Correlation_Matrix is
      M : Fo.Correlation_Matrix := [others => [others => R]];
   begin
      for I in 1 .. Max loop
         M (I, I) := 1.0;
      end loop;
      return M;
   end Corr_Fo;
   function Corr_H (R : Long_Float) return H.Correlation_Matrix is
      M : H.Correlation_Matrix := [others => [others => R]];
   begin
      for I in 1 .. Max loop
         M (I, I) := 1.0;
      end loop;
      return M;
   end Corr_H;
   function Corr_MT (R : Long_Float) return MT.Correlation_Matrix is
      M : MT.Correlation_Matrix := [others => [others => R]];
   begin
      for I in 1 .. Max loop
         M (I, I) := 1.0;
      end loop;
      return M;
   end Corr_MT;

   --  The plain call by name.
   function Call_Plain (Name : String; V : Vector) return Outcome is
   begin
      case Name is
         when "convection::grashof" =>
            return Conv (C.Grashof (V (1), V (2), V (3), V (4), V (5)));
         when "convection::rayleigh" =>
            return Conv (C.Rayleigh (V (1), V (2), V (3), V (4), V (5), V (6)));
         when "convection::richardson" =>
            return Conv (C.Richardson (V (1), V (2), V (3), V (4), V (5)));
         when "convection::eckert" =>
            return Conv (C.Eckert (V (1), V (2), V (3)));
         when "flow::reynolds" =>
            return Conv (Fl.Reynolds (V (1), V (2), V (3), V (4)));
         when "flow::reynolds_kinematic" =>
            return Conv (Fl.Reynolds_Kinematic (V (1), V (2), V (3)));
         when "flow::mach" =>
            return Conv (Fl.Mach (V (1), V (2)));
         when "flow::froude" =>
            return Conv (Fl.Froude (V (1), V (2), V (3)));
         when "flow::euler" =>
            return Conv (Fl.Euler (V (1), V (2), V (3)));
         when "forces::strouhal" =>
            return Conv (Fo.Strouhal (V (1), V (2), V (3)));
         when "forces::knudsen" =>
            return Conv (Fo.Knudsen (V (1), V (2)));
         when "forces::weber" =>
            return Conv (Fo.Weber (V (1), V (2), V (3), V (4)));
         when "forces::capillary" =>
            return Conv (Fo.Capillary (V (1), V (2), V (3)));
         when "forces::bond" =>
            return Conv (Fo.Bond (V (1), V (2), V (3), V (4)));
         when "forces::archimedes" =>
            return Conv (Fo.Archimedes (V (1), V (2), V (3), V (4), V (5)));
         when "forces::galilei" =>
            return Conv (Fo.Galilei (V (1), V (2), V (3)));
         when "forces::morton" =>
            return Conv (Fo.Morton (V (1), V (2), V (3), V (4), V (5)));
         when "forces::ohnesorge" =>
            return Conv (Fo.Ohnesorge (V (1), V (2), V (3), V (4)));
         when "forces::dean" =>
            return Conv (Fo.Dean (V (1), V (2), V (3), V (4), V (5)));
         when "forces::rossby" =>
            return Conv (Fo.Rossby (V (1), V (2), V (3)));
         when "forces::ekman" =>
            return Conv (Fo.Ekman (V (1), V (2), V (3)));
         when "forces::cauchy" =>
            return Conv (Fo.Cauchy (V (1), V (2), V (3)));
         when "forces::stokes_number" =>
            return Conv (Fo.Stokes_Number (V (1), V (2), V (3)));
         when "forces::hartmann" =>
            return Conv (Fo.Hartmann (V (1), V (2), V (3), V (4)));
         when "heat::prandtl" =>
            return Conv (H.Prandtl (V (1), V (2), V (3)));
         when "heat::nusselt" =>
            return Conv (H.Nusselt (V (1), V (2), V (3)));
         when "heat::biot" =>
            return Conv (H.Biot (V (1), V (2), V (3)));
         when "heat::peclet" =>
            return Conv (H.Peclet (V (1), V (2), V (3)));
         when "heat::stanton" =>
            return Conv (H.Stanton (V (1), V (2), V (3), V (4)));
         when "heat::fourier" =>
            return Conv (H.Fourier (V (1), V (2), V (3)));
         when "heat::jakob" =>
            return Conv (H.Jakob (V (1), V (2), V (3)));
         when "heat::stefan" =>
            return Conv (H.Stefan (V (1), V (2), V (3)));
         when "heat::graetz" =>
            return Conv (H.Graetz (V (1), V (2), V (3), V (4)));
         when "heat::boiling" =>
            return Conv (H.Boiling (V (1), V (2), V (3)));
         when "mass::schmidt" =>
            return Conv (MT.Schmidt (V (1), V (2)));
         when "mass::sherwood" =>
            return Conv (MT.Sherwood (V (1), V (2), V (3)));
         when "mass::lewis" =>
            return Conv (MT.Lewis (V (1), V (2)));
         when "mass::mass_peclet" =>
            return Conv (MT.Mass_Peclet (V (1), V (2), V (3)));
         when "mass::damkohler" =>
            return Conv (MT.Damkohler (V (1), V (2), V (3)));
         when "mass::thiele_modulus" =>
            return Conv (MT.Thiele_Modulus (V (1), V (2), V (3)));
         when "mass::mass_stanton" =>
            return Conv (MT.Mass_Stanton (V (1), V (2)));
         when "mass::mass_biot" =>
            return Conv (MT.Mass_Biot (V (1), V (2), V (3)));

         when others =>
            raise Program_Error with "unknown function " & Name;
      end case;
   end Call_Plain;

   --  The measured call with correlation R off the diagonal.
   function Call_Measured
     (Name : String; V, S : Vector; R : Long_Float) return Outcome is
   begin
      case Name is
         when "convection::grashof" =>
            return Conv (C.Grashof ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), (V (5), S (5)), Corr_C (R)));
         when "convection::rayleigh" =>
            return Conv (C.Rayleigh ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), (V (5), S (5)), (V (6), S (6)), Corr_C (R)));
         when "convection::richardson" =>
            return Conv (C.Richardson ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), (V (5), S (5)), Corr_C (R)));
         when "convection::eckert" =>
            return Conv (C.Eckert ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_C (R)));
         when "flow::reynolds" =>
            return Conv (Fl.Reynolds ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), Corr_Fl (R)));
         when "flow::reynolds_kinematic" =>
            return Conv (Fl.Reynolds_Kinematic ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_Fl (R)));
         when "flow::mach" =>
            return Conv (Fl.Mach ((V (1), S (1)), (V (2), S (2)), Corr_Fl (R)));
         when "flow::froude" =>
            return Conv (Fl.Froude ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_Fl (R)));
         when "flow::euler" =>
            return Conv (Fl.Euler ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_Fl (R)));
         when "forces::strouhal" =>
            return Conv (Fo.Strouhal ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_Fo (R)));
         when "forces::knudsen" =>
            return Conv (Fo.Knudsen ((V (1), S (1)), (V (2), S (2)), Corr_Fo (R)));
         when "forces::weber" =>
            return Conv (Fo.Weber ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), Corr_Fo (R)));
         when "forces::capillary" =>
            return Conv (Fo.Capillary ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_Fo (R)));
         when "forces::bond" =>
            return Conv (Fo.Bond ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), Corr_Fo (R)));
         when "forces::archimedes" =>
            return Conv (Fo.Archimedes ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), (V (5), S (5)), Corr_Fo (R)));
         when "forces::galilei" =>
            return Conv (Fo.Galilei ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_Fo (R)));
         when "forces::morton" =>
            return Conv (Fo.Morton ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), (V (5), S (5)), Corr_Fo (R)));
         when "forces::ohnesorge" =>
            return Conv (Fo.Ohnesorge ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), Corr_Fo (R)));
         when "forces::dean" =>
            return Conv (Fo.Dean ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), (V (5), S (5)), Corr_Fo (R)));
         when "forces::rossby" =>
            return Conv (Fo.Rossby ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_Fo (R)));
         when "forces::ekman" =>
            return Conv (Fo.Ekman ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_Fo (R)));
         when "forces::cauchy" =>
            return Conv (Fo.Cauchy ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_Fo (R)));
         when "forces::stokes_number" =>
            return Conv (Fo.Stokes_Number ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_Fo (R)));
         when "forces::hartmann" =>
            return Conv (Fo.Hartmann ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), Corr_Fo (R)));
         when "heat::prandtl" =>
            return Conv (H.Prandtl ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_H (R)));
         when "heat::nusselt" =>
            return Conv (H.Nusselt ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_H (R)));
         when "heat::biot" =>
            return Conv (H.Biot ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_H (R)));
         when "heat::peclet" =>
            return Conv (H.Peclet ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_H (R)));
         when "heat::stanton" =>
            return Conv (H.Stanton ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), Corr_H (R)));
         when "heat::fourier" =>
            return Conv (H.Fourier ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_H (R)));
         when "heat::jakob" =>
            return Conv (H.Jakob ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_H (R)));
         when "heat::stefan" =>
            return Conv (H.Stefan ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_H (R)));
         when "heat::graetz" =>
            return Conv (H.Graetz ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), Corr_H (R)));
         when "heat::boiling" =>
            return Conv (H.Boiling ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_H (R)));
         when "mass::schmidt" =>
            return Conv (MT.Schmidt ((V (1), S (1)), (V (2), S (2)), Corr_MT (R)));
         when "mass::sherwood" =>
            return Conv (MT.Sherwood ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_MT (R)));
         when "mass::lewis" =>
            return Conv (MT.Lewis ((V (1), S (1)), (V (2), S (2)), Corr_MT (R)));
         when "mass::mass_peclet" =>
            return Conv (MT.Mass_Peclet ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_MT (R)));
         when "mass::damkohler" =>
            return Conv (MT.Damkohler ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_MT (R)));
         when "mass::thiele_modulus" =>
            return Conv (MT.Thiele_Modulus ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_MT (R)));
         when "mass::mass_stanton" =>
            return Conv (MT.Mass_Stanton ((V (1), S (1)), (V (2), S (2)), Corr_MT (R)));
         when "mass::mass_biot" =>
            return Conv (MT.Mass_Biot ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), Corr_MT (R)));

         when others =>
            raise Program_Error with "unknown function " & Name;
      end case;
   end Call_Measured;

   --  The measured call with the correlation omitted.
   function Call_Default (Name : String; V, S : Vector) return Outcome is
   begin
      case Name is
         when "convection::grashof" =>
            return Conv (C.Grashof ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), (V (5), S (5))));
         when "convection::rayleigh" =>
            return Conv (C.Rayleigh ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), (V (5), S (5)), (V (6), S (6))));
         when "convection::richardson" =>
            return Conv (C.Richardson ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), (V (5), S (5))));
         when "convection::eckert" =>
            return Conv (C.Eckert ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "flow::reynolds" =>
            return Conv (Fl.Reynolds ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4))));
         when "flow::reynolds_kinematic" =>
            return Conv (Fl.Reynolds_Kinematic ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "flow::mach" =>
            return Conv (Fl.Mach ((V (1), S (1)), (V (2), S (2))));
         when "flow::froude" =>
            return Conv (Fl.Froude ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "flow::euler" =>
            return Conv (Fl.Euler ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "forces::strouhal" =>
            return Conv (Fo.Strouhal ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "forces::knudsen" =>
            return Conv (Fo.Knudsen ((V (1), S (1)), (V (2), S (2))));
         when "forces::weber" =>
            return Conv (Fo.Weber ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4))));
         when "forces::capillary" =>
            return Conv (Fo.Capillary ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "forces::bond" =>
            return Conv (Fo.Bond ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4))));
         when "forces::archimedes" =>
            return Conv (Fo.Archimedes ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), (V (5), S (5))));
         when "forces::galilei" =>
            return Conv (Fo.Galilei ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "forces::morton" =>
            return Conv (Fo.Morton ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), (V (5), S (5))));
         when "forces::ohnesorge" =>
            return Conv (Fo.Ohnesorge ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4))));
         when "forces::dean" =>
            return Conv (Fo.Dean ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4)), (V (5), S (5))));
         when "forces::rossby" =>
            return Conv (Fo.Rossby ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "forces::ekman" =>
            return Conv (Fo.Ekman ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "forces::cauchy" =>
            return Conv (Fo.Cauchy ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "forces::stokes_number" =>
            return Conv (Fo.Stokes_Number ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "forces::hartmann" =>
            return Conv (Fo.Hartmann ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4))));
         when "heat::prandtl" =>
            return Conv (H.Prandtl ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "heat::nusselt" =>
            return Conv (H.Nusselt ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "heat::biot" =>
            return Conv (H.Biot ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "heat::peclet" =>
            return Conv (H.Peclet ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "heat::stanton" =>
            return Conv (H.Stanton ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4))));
         when "heat::fourier" =>
            return Conv (H.Fourier ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "heat::jakob" =>
            return Conv (H.Jakob ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "heat::stefan" =>
            return Conv (H.Stefan ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "heat::graetz" =>
            return Conv (H.Graetz ((V (1), S (1)), (V (2), S (2)), (V (3), S (3)), (V (4), S (4))));
         when "heat::boiling" =>
            return Conv (H.Boiling ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "mass::schmidt" =>
            return Conv (MT.Schmidt ((V (1), S (1)), (V (2), S (2))));
         when "mass::sherwood" =>
            return Conv (MT.Sherwood ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "mass::lewis" =>
            return Conv (MT.Lewis ((V (1), S (1)), (V (2), S (2))));
         when "mass::mass_peclet" =>
            return Conv (MT.Mass_Peclet ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "mass::damkohler" =>
            return Conv (MT.Damkohler ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "mass::thiele_modulus" =>
            return Conv (MT.Thiele_Modulus ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));
         when "mass::mass_stanton" =>
            return Conv (MT.Mass_Stanton ((V (1), S (1)), (V (2), S (2))));
         when "mass::mass_biot" =>
            return Conv (MT.Mass_Biot ((V (1), S (1)), (V (2), S (2)), (V (3), S (3))));

         when others =>
            raise Program_Error with "unknown function " & Name;
      end case;
   end Call_Default;

   --  Split a comma separated list of numbers.
   procedure Numbers (Text : String; V : out Vector; N : out Natural) is
      First : Positive := Text'First;
   begin
      V := [others => 0.0];
      N := 0;
      for I in Text'Range loop
         if Text (I) = ',' or else I = Text'Last then
            N := N + 1;
            V (N) :=
              Long_Float'Value
                (Text (First .. (if Text (I) = ',' then I - 1 else I)));
            First := I + 1;
         end if;
      end loop;
   end Numbers;

   function Near (A, B, Tol : Long_Float) return Boolean
   is (abs (A - B) <= Tol * Long_Float'Max (abs B, 1.0e-300));

   Zero : Long_Float := 0.0;

   procedure Reference is
      File  : Ada.Text_IO.File_Type;
      Lines : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../tests/data/uncertain_reference.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line   : constant String := Ada.Text_IO.Get_Line (File);
            Tab    : array (1 .. 7) of Natural := [others => 0];
            T      : Natural := 0;
            V, S, G : Vector;
            N, M, K, Q : Natural;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for I in Line'Range loop
                  if Line (I) = ASCII.HT then
                     T := T + 1;
                     Tab (T) := I;
                  end if;
               end loop;
               declare
                  Name : constant String := Line (Line'First .. Tab (1) - 1);
                  Vs   : constant String := Line (Tab (1) + 1 .. Tab (2) - 1);
                  Ss   : constant String := Line (Tab (2) + 1 .. Tab (3) - 1);
                  Rs   : constant String := Line (Tab (3) + 1 .. Tab (4) - 1);
                  Gs   : constant String := Line (Tab (4) + 1 .. Tab (5) - 1);
                  Us   : constant String := Line (Tab (5) + 1 .. Tab (6) - 1);
                  Ts   : constant String := Line (Tab (6) + 1 .. Line'Last);
                  Sd   : Vector;
                  R    : Long_Float;
                  Tol  : Long_Float;
               begin
                  Numbers (Vs, V, N);
                  Numbers (Ss, S, M);
                  Numbers (Gs, G, K);
                  Numbers (Us, Sd, Q);
                  R := Long_Float'Value (Rs);
                  Tol := Long_Float'Value (Ts);
                  Lines := Lines + 1;
                  declare
                     P : constant Outcome := Call_Plain (Name, V);
                     A : constant Outcome := Call_Measured (Name, V, S, R);
                  begin
                     Check (P.Ok and then A.Ok, Name & ": succeeds");
                     Check (A.Value = P.Value, Name & ": nominal bits");
                     Check (A.Count = N, Name & ": gradient length");
                     Check (Near (A.Std, Sd (1), Tol), Name & ": std_dev");
                     for I in 1 .. K loop
                        Check (Near (A.Gradient (I), G (I), Tol),
                               Name & ": gradient" & I'Image);
                     end loop;
                     if R = 0.0 then
                        declare
                           B : constant Outcome := Call_Default (Name, V, S);
                        begin
                           Check (B.Std = A.Std, Name & ": default corr");
                        end;
                     end if;
                  end;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Check (Lines = 168, "every reference line was replayed");
   end Reference;

   procedure Scenarios is
      A : Outcome;
      Inf : constant Long_Float := 1.0 / Zero;
      Nan : constant Long_Float := Zero / Zero;
      One : constant Vector := [1 .. 4 => 1.0, others => 0.0];
   begin
      --  Invalid deviations are named; invalid nominal values keep the
      --  plain reason.
      for Bad of [-1.0, Inf, Nan] loop
         A := Call_Measured ("flow::reynolds", One, [others => Bad], 0.0);
         Check (not A.Ok and then Has (A.Fault, "Std_Dev"), "bad Std_Dev");
      end loop;
      A := Call_Measured ("flow::reynolds", [-1.0, 1.0, 1.0, 1.0],
                          [others => 0.0], 0.0);
      Check
        (not A.Ok and then Has (A.Fault, "invalid input rho"), "plain reason");
      --  A deviation that reaches the limit of a range is a note only.
      A := Call_Measured ("flow::reynolds", One, [0.0, 0.6, 0.0, 0.0], 0.0);
      Check (A.Ok and then Has (A.Note, "near_limit: v"), "near_limit note");
      Check (A.Ok and then A.Count = 4, "near_limit keeps the full result");
      --  A deviation across the pole of Eckert makes the output unavailable.
      A := Call_Measured ("convection::eckert", [1.0, 1.0, 0.1],
                          [0.0, 0.0, 0.1], 0.0);
      Check (not A.Ok and then Has (A.Fault, "unavailable"), "pole");
      declare
         R : constant C.Measured_Result :=
           C.Eckert ((1.0, 0.0), (1.0, 0.0), (0.1, 0.1));
         X : Long_Float;
         Raised : Boolean := False;
      begin
         begin
            X := C.Value (R);
         exception
            when C.Unavailable_Value =>
               Raised := True;
               X := 0.0;
         end;
         Check (Raised and then X = 0.0, "reading raises the binding error");
      end;
      --  An exact input has a gradient but adds no deviation.
      A := Call_Default ("flow::mach", [3.0, 2.0, 0.0, 0.0],
                         [0.0, 0.0, 0.0, 0.0]);
      Check (A.Ok and then A.Std = 0.0 and then A.Gradient (1) = 0.5,
             "exact inputs");
   end Scenarios;

begin
   Reference;
   Scenarios;
   if Failures = 0 then
      Ada.Text_IO.Put_Line ("PASS: measured tests");
   else
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Measured_Tests;
