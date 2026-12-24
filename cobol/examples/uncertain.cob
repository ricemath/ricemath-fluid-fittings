IDENTIFICATION DIVISION.
PROGRAM-ID. UNCERTAIN.
*> Measured calls (-U entries) and note handling. Run from the repository root.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMFFCONS.
COPY RMFFDET.
COPY RMFFUDAT.
01 SHOW PIC -9.9999.
01 STATUS-SHOW PIC Z(8)9.
01 POSITION-SHOW PIC 9.
01 KIND-SHOW PIC 9.
LINKAGE SECTION.
01 NOTE-TEXT PIC X(64).
PROCEDURE DIVISION.
MAIN.
    *> Move a loss coefficient (K) of 0.5 from a 0.05 m pipe to a 0.1 m pipe.
    MOVE 0.5 TO RM-U-X(1)
    MOVE 0.05 TO RM-U-X(2)
    MOVE 0.1 TO RM-U-X(3)
    MOVE 0.01 TO RM-U-S(1)
    MOVE 0 TO RM-U-S(2) RM-U-S(3)
    PERFORM CHANGE-K-BASIS-U
    IF RM-U-STATUS NOT = RM-OK OR RM-U-NOTE NOT = 0
        STOP RUN RETURNING 1
    END-IF
    MOVE RM-U-VALUE TO SHOW
    DISPLAY "change_k_basis value = " SHOW
    MOVE RM-U-STD-DEV TO SHOW
    DISPLAY "change_k_basis std_dev = " SHOW
    MOVE RM-U-GRAD(1) TO SHOW
    DISPLAY "gradient of k1 = " SHOW
    *> A Cv of 0.1 with a std_dev of 0.1 reaches below zero: a note, not an error.
    MOVE 0.1 TO RM-U-X(1)
    MOVE 0.1 TO RM-U-S(1)
    PERFORM CV-TO-KV-U
    MOVE RM-U-STATUS TO STATUS-SHOW
    DISPLAY "status = " FUNCTION TRIM(STATUS-SHOW)
    PERFORM NOTE-TEXT-U
    MOVE RM-U-NOTE-KIND TO KIND-SHOW
    MOVE RM-U-NOTE-POSITION TO POSITION-SHOW
    SET ADDRESS OF NOTE-TEXT TO RM-U-NOTE-PTR
    DISPLAY "note kind = " KIND-SHOW " input position = " POSITION-SHOW
    DISPLAY "note = " FUNCTION TRIM(NOTE-TEXT)
    *> A negative std_dev is an error that names std_dev.
    MOVE -1 TO RM-U-S(1)
    PERFORM CV-TO-KV-U
    MOVE RM-U-STATUS TO STATUS-SHOW
    DISPLAY "status = " FUNCTION TRIM(STATUS-SHOW)
    DISPLAY "field = " FUNCTION TRIM(RM-DET-FIELD)
    *> A negative nominal value keeps the plain error.
    MOVE -1 TO RM-U-X(1)
    MOVE 0 TO RM-U-S(1)
    PERFORM CV-TO-KV-U
    MOVE RM-U-STATUS TO STATUS-SHOW
    DISPLAY "status = " FUNCTION TRIM(STATUS-SHOW)
    DISPLAY "field = " FUNCTION TRIM(RM-DET-FIELD)
    STOP RUN.
COPY RMFFUNC.
