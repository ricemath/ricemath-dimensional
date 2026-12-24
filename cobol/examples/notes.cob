*> Example: a measured call and its note. Schmidt number of a fluid with nu = 1.0 +/- 0.6 and
*> d = 3.0 (exact). The two-standard-deviation interval of nu leaves its range, so the call
*> succeeds and the note says near_limit. Build it like the tests of cobol/tests/run.sh.
IDENTIFICATION DIVISION.
PROGRAM-ID. NOTES.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCODES.
COPY RMDETAIL.
COPY RMUNC.
PROCEDURE DIVISION.
MAIN-PARAGRAPH.
    MOVE 1.0 TO UNC-VALUE(1)
    MOVE 3.0 TO UNC-VALUE(2)
    MOVE 0.6 TO UNC-SD(1)
    MOVE 0 TO UNC-SD(2)
    PERFORM SCHMIDT-U
    DISPLAY "status " UNC-STATUS
    DISPLAY "value " UNC-OUT-VALUE " std_dev " UNC-OUT-SD
    DISPLAY "gradient " UNC-GRAD(1) " " UNC-GRAD(2)
    PERFORM NOTE-TEXT-U
    DISPLAY "note " FUNCTION TRIM(UNC-TEXT)
    STOP RUN.

COPY RMUNCALL.
