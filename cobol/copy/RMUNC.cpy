*> Data of the -U entries of RMUNCALL.cpy (free format). Include it in WORKING-STORAGE after
*> RMDETAIL. Arrays hold up to 7 inputs; the matrix UNC-CORR is n by n in row-major order.
01 UNC-VALUES.
   05 UNC-VALUE              COMP-2 OCCURS 7 TIMES.
01 UNC-SDS.
   05 UNC-SD                 COMP-2 OCCURS 7 TIMES.
01 UNC-CORRS.
   05 UNC-CORR               COMP-2 OCCURS 49 TIMES.
01 UNC-GRADS.
   05 UNC-GRAD               COMP-2 OCCURS 7 TIMES.
01 UNC-OUT-VALUE            COMP-2.
01 UNC-OUT-SD               COMP-2.
01 UNC-NOTE                 BINARY-LONG VALUE 0.
01 UNC-NOTE-KIND            BINARY-LONG VALUE 0.
01 UNC-NOTE-INPUT           BINARY-LONG VALUE 0.
01 UNC-N                    BINARY-LONG VALUE 0.
01 UNC-STATUS               BINARY-LONG VALUE 0.
01 UNC-USE-CORR             BINARY-LONG VALUE 0.
01 UNC-CORR-PTR             USAGE POINTER.
01 UNC-NAMES.
   05 UNC-NAME               PIC X(16) OCCURS 7 TIMES.
01 UNC-TEXT                 PIC X(40).
