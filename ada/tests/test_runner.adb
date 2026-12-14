with AUnit.Reporter.Text;
with AUnit.Run;
with Base_Tests;

procedure Test_Runner is
   procedure Run is new AUnit.Run.Test_Runner (Base_Tests.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Runner;
