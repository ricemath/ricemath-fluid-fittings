IDENTIFICATION DIVISION.
PROGRAM-ID. FUNCTIONS.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMFFCONS.
COPY RMFFDET.
01 A1 COMP-2.
01 A2 COMP-2.
01 A3 COMP-2.
01 A4 COMP-2.
01 A5 COMP-2.
01 A6 COMP-2.
01 A7 COMP-2.
01 METER-CODE PIC S9(9) COMP-5.
01 RESULT COMP-2.
01 RESULT-SHOW PIC -(6)9.9999.
01 STATUS-CODE PIC S9(9) COMP-5.
PROCEDURE DIVISION.
MAIN.
    *> Group: valve and flow coefficients. Cv 10 as Kv.
    MOVE 10 TO A1
    CALL "rm_fluidfittings_cv_to_kv" USING BY VALUE A1
        BY REFERENCE RESULT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    PERFORM SHOW-RESULT
    DISPLAY "cv_to_kv(10) = " RESULT-SHOW
    *> Group: pressure drop and basis. K 0.5, density 998 kg/m^3, speed 2 m/s.
    MOVE 0.5 TO A1
    MOVE 998 TO A2
    MOVE 2 TO A3
    CALL "rm_fluidfittings_pressure_drop" USING BY VALUE A1 BY VALUE A2 BY VALUE A3
        BY REFERENCE RESULT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    PERFORM SHOW-RESULT
    DISPLAY "pressure_drop(0.5, 998, 2) = " RESULT-SHOW
    *> Group: sudden and gradual changes of pipe size.
    MOVE 0.05 TO A1
    MOVE 0.1 TO A2
    CALL "rm_fluidfittings_expansion_sudden" USING BY VALUE A1 BY VALUE A2
        BY REFERENCE RESULT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    PERFORM SHOW-RESULT
    DISPLAY "expansion_sudden(0.05, 0.1) = " RESULT-SHOW
    *> Group: pipe entrances and exits. This function has no input.
    CALL "rm_fluidfittings_entrance_sharp" USING
        BY REFERENCE RESULT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    PERFORM SHOW-RESULT
    DISPLAY "entrance_sharp() = " RESULT-SHOW
    *> Group: pipe bends. A turn of 45 degrees.
    MOVE 45 TO A1
    CALL "rm_fluidfittings_bend_miter" USING BY VALUE A1
        BY REFERENCE RESULT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    PERFORM SHOW-RESULT
    DISPLAY "bend_miter(45) = " RESULT-SHOW
    *> Group: orifice plates. Pipe 0.1 m, hole 0.05 m, discharge coefficient 0.6.
    MOVE 0.1 TO A1
    MOVE 0.05 TO A2
    MOVE 0.6 TO A3
    CALL "rm_fluidfittings_orifice_loss_coefficient" USING BY VALUE A1 BY VALUE A2
        BY VALUE A3 BY REFERENCE RESULT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    PERFORM SHOW-RESULT
    DISPLAY "orifice_loss_coefficient(0.1, 0.05, 0.6) = " RESULT-SHOW
    *> Group: nozzles and venturi nozzles. Pipe 0.1 m, throat 0.05 m.
    MOVE 0.1 TO A1
    MOVE 0.05 TO A2
    CALL "rm_fluidfittings_venturi_nozzle_coefficient" USING BY VALUE A1 BY VALUE A2
        BY REFERENCE RESULT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    PERFORM SHOW-RESULT
    DISPLAY "venturi_nozzle_coefficient(0.1, 0.05) = " RESULT-SHOW
    *> Group: flow through a meter. Meter code 5 is the venturi nozzle.
    MOVE 5 TO METER-CODE
    MOVE 0.1 TO A1
    MOVE 0.05 TO A2
    MOVE 100 TO A3
    MOVE 998 TO A4
    MOVE 0.001 TO A5
    MOVE 1 TO A6
    CALL "rm_fluidfittings_mass_flow" USING BY VALUE METER-CODE BY VALUE A1 BY VALUE A2
        BY VALUE A3 BY VALUE A4 BY VALUE A5 BY VALUE A6
        BY REFERENCE RESULT BY REFERENCE RM-DETAIL RETURNING STATUS-CODE
    PERFORM SHOW-RESULT
    DISPLAY "mass_flow(5, 0.1, 0.05, 100, 998, 0.001, 1) = " RESULT-SHOW
    STOP RUN.

SHOW-RESULT.
    IF STATUS-CODE NOT = RM-OK
        DISPLAY "call failed"
        STOP RUN RETURNING 1
    END-IF
    COMPUTE RESULT-SHOW ROUNDED = RESULT.
