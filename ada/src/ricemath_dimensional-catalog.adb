package body Ricemath_Dimensional.Catalog
  with SPARK_Mode => On
is
   function Find (Symbol : String) return Result is
   begin
      for I in Numbers'Range loop
         if Image (Numbers (I).Symbol) = Symbol then
            return (True, Numbers (I)'Access);
         end if;
      end loop;
      return (False, Invalid ("symbol", "must be a known catalog symbol"));
   end Find;
end Ricemath_Dimensional.Catalog;
