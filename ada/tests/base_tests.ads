with AUnit.Test_Suites;

--  Library-level package: AUnit needs library-level test routines.
package Base_Tests is

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

end Base_Tests;
