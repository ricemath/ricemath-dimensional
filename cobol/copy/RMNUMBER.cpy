*> rm_dimensional_number: a named dimensionless number of the catalog.
01 RM-NUMBER.
   05 RM-N-SYMBOL            PIC X(8).
   05 RM-N-NAME              PIC X(32).
   05 RM-N-FUNCTION          PIC X(16).
   05 RM-N-DEFINITION        PIC X(32).
   05 RM-N-DENOMINATOR       BINARY-LONG.
   05 RM-N-FACTOR-COUNT      BINARY-LONG.
   05 RM-N-FACTOR OCCURS 6 TIMES.
      10 RM-F-EXPONENT-OF    BINARY-LONG OCCURS 7 TIMES.
      10 RM-F-EXPONENT       BINARY-LONG.
      10 RM-F-NAME           PIC X(8).
