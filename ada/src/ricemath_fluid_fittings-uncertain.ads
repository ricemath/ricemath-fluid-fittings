with Ricemath_Fluid_Fittings.Basis;
with Ricemath_Fluid_Fittings.Bend;
with Ricemath_Fluid_Fittings.Contraction;
with Ricemath_Fluid_Fittings.Diffuser;
with Ricemath_Fluid_Fittings.Entrance;
with Ricemath_Fluid_Fittings.Expansion;
with Ricemath_Fluid_Fittings.Flow;
with Ricemath_Fluid_Fittings.Nozzle;
with Ricemath_Fluid_Fittings.Orifice_Plate;
with Ricemath_Fluid_Fittings.Valve;

generic
   type Real is digits <>;
package Ricemath_Fluid_Fittings.Uncertain with SPARK_Mode => Off is
   --  Measured inputs use IEEE arithmetic and forward-mode derivatives.
   --  The plain subprograms are unchanged; the overloads here take Measured
   --  arguments in the same order and return a Call_Result.
   package N is new Numerics (Real);
   package Plain_Basis is new Basis (Real);
   package Plain_Bend is new Bend (Real);
   package Plain_Contraction is new Contraction (Real);
   package Plain_Diffuser is new Diffuser (Real);
   package Plain_Entrance is new Entrance (Real);
   package Plain_Expansion is new Expansion (Real);
   package Plain_Flow is new Flow (Real);
   package Plain_Nozzle is new Nozzle (Real);
   package Plain_Orifice is new Orifice_Plate (Real);
   package Plain_Valve is new Valve (Real);

   Max_Inputs : constant := 8;
   type Vector is array (1 .. Max_Inputs) of Real;
   type Correlation is array (1 .. Max_Inputs, 1 .. Max_Inputs) of Real;
   --  Entry (I, J) is the correlation of input I and input J, in plain
   --  argument order. The default is the identity.
   Identity   : constant Correlation :=
     [for I in 1 .. Max_Inputs =>
        [for J in 1 .. Max_Inputs => (if I = J then 1.0 else 0.0)]];

   --  A value with its standard deviation in the unit of the value. A
   --  temperature deviation is a difference. Zero means exact.
   type Measured is record
      Value   : Real;
      Std_Dev : Real;
   end record;

   function Exact (Value : Real) return Measured
   is (Value => Value, Std_Dev => 0.0);

   Unavailable : exception;
   --  Raised when the value of an unavailable output is read.

   type Note_Kind is (No_Note, Near_Limit);
   type Note is record
      Kind   : Note_Kind := No_Note;
      Length : Natural := 0;
      Input  : String (1 .. 8) := [others => ' '];
   end record;
   --  "" without a note, else "near_limit: <input>".
   function Image (Item : Note) return String;

   type Output is private;
   function Is_Available (Item : Output) return Boolean;
   --  Value, Std_Dev, Note: raise Unavailable for an unavailable output.
   function Value (Item : Output) return Real;
   function Std_Dev (Item : Output) return Real;
   function Note_Of (Item : Output) return Note;
   function Reason (Item : Output) return String;

   type Call_Result
     (Success       : Boolean;
      Fault_Kind    : Error_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      case Success is
         when True =>
            Result   : Output;
            Count    : Positive;
            Gradient : Vector;

         when False =>
            Fault : Error (Fault_Kind, Name_Length, Reason_Length);
      end case;
   end record;

   --  Invalid_Input named "std_dev" for a negative, infinite or NaN
   --  deviation (the Reason names the input); else the plain errors.
   function Change_K_Basis
     (K1, D1, D2 : Measured; R : Correlation := Identity) return Call_Result;
   function Pressure_Drop
     (K, Rho, V : Measured; R : Correlation := Identity) return Call_Result;
   function K_From_Pressure_Drop
     (Dp, Rho, V : Measured; R : Correlation := Identity) return Call_Result;
   function Bend_Rounded
     (D, Rc, Angle, Fd : Measured; R : Correlation := Identity)
      return Call_Result;
   function Bend_Miter
     (Angle : Measured; R : Correlation := Identity) return Call_Result;
   function Expansion_Sudden
     (D1, D2 : Measured; R : Correlation := Identity) return Call_Result;

   function Cv_To_Kv
     (Cv : Measured; R : Correlation := Identity) return Call_Result;
   function Kv_To_Cv
     (Kv : Measured; R : Correlation := Identity) return Call_Result;
   function K_To_Kv
     (K, D : Measured; R : Correlation := Identity) return Call_Result;
   function Kv_To_K
     (Kv, D : Measured; R : Correlation := Identity) return Call_Result;
   function K_To_Cv
     (K, D : Measured; R : Correlation := Identity) return Call_Result;
   function Cv_To_K
     (Cv, D : Measured; R : Correlation := Identity) return Call_Result;

   --  Entrance_Rounded and Entrance_Distance have a seam: within two
   --  deviations of it the result has a near_limit note, or is unavailable
   --  when the formula jumps.
   function Entrance_Rounded
     (D, Rc : Measured; R : Correlation := Identity) return Call_Result;
   function Entrance_Angled
     (Angle : Measured; R : Correlation := Identity) return Call_Result;
   function Entrance_Beveled
     (D, L, Angle : Measured; R : Correlation := Identity) return Call_Result;
   function Entrance_Beveled_Orifice
     (D, D_O, L, Angle : Measured; R : Correlation := Identity)
      return Call_Result;
   function Entrance_Distance
     (D, T : Measured; R : Correlation := Identity) return Call_Result;

   function Contraction_Sudden
     (D1, D2 : Measured; R : Correlation := Identity) return Call_Result;
   function Contraction_Rounded
     (D1, D2, Rc : Measured; R : Correlation := Identity) return Call_Result;
   function Contraction_Conical
     (D1, D2, Angle, Fd : Measured; R : Correlation := Identity)
      return Call_Result;
   --  Contraction_Beveled has a seam at d2 = d1, where the formula jumps.
   function Contraction_Beveled
     (D1, D2, L, Angle : Measured; R : Correlation := Identity)
      return Call_Result;
   --  Diffuser_Conical has seams at angle 20 and 60 and at d1 / d2 = 0.5.
   function Diffuser_Conical
     (D1, D2, Angle, Fd : Measured; R : Correlation := Identity)
      return Call_Result;
   function Diffuser_Curved
     (D1, D2, L : Measured; R : Correlation := Identity) return Call_Result;
   function Diffuser_Pipe_Reducer
     (D1, D2, L, Fd1, Fd2 : Measured; R : Correlation := Identity)
      return Call_Result;

   --  Meter functions. Orifice_Coefficient, Mass_Flow and
   --  Differential_Pressure of an orifice meter have a corner at d = 0.07112
   --  m: within two deviations of it the result has a near_limit note.
   function Orifice_Coefficient
     (D, D_O, Re_D : Measured; Arrangement : Taps; R : Correlation := Identity)
      return Call_Result;
   function Orifice_Expansibility
     (D, D_O, P1, P2, Kappa : Measured; R : Correlation := Identity)
      return Call_Result;
   function Orifice_Pressure_Loss
     (D, D_O, C, Dp : Measured; R : Correlation := Identity)
      return Call_Result;
   function Orifice_Loss_Coefficient
     (D, D_O, C : Measured; R : Correlation := Identity) return Call_Result;
   function Orifice_Quarter_Circle_Coefficient
     (D, D_O : Measured; R : Correlation := Identity) return Call_Result;
   function Orifice_Coefficient_From_Loss
     (D, D_O, K : Measured; R : Correlation := Identity) return Call_Result;
   function Isa_1932_Nozzle_Coefficient
     (D, D_O, Re_D : Measured; R : Correlation := Identity) return Call_Result;
   function Long_Radius_Nozzle_Coefficient
     (D, D_O, Re_D : Measured; R : Correlation := Identity) return Call_Result;
   function Venturi_Nozzle_Coefficient
     (D, D_O : Measured; R : Correlation := Identity) return Call_Result;
   function Nozzle_Expansibility
     (D, D_O, P1, P2, Kappa : Measured; R : Correlation := Identity)
      return Call_Result;
   function Mass_Flow
     (Instrument                   : Meter;
      D, D_O, Dp, Rho, Mu, Epsilon : Measured;
      R                            : Correlation := Identity)
      return Call_Result;
   function Differential_Pressure
     (Instrument                   : Meter;
      D, D_O, Qm, Rho, Mu, Epsilon : Measured;
      R                            : Correlation := Identity)
      return Call_Result;

private
   --  Forward-mode value with a derivative for each input.
   type Dual is record
      V : Real;
      D : Vector;
   end record;
   type Duals is array (1 .. Max_Inputs) of Dual;

   Zeros : constant Vector := [others => 0.0];
   --  An input limit: a deviation whose two-sigma interval leaves the range
   --  gives a Near_Limit note.
   type Limit is record
      Name   : String (1 .. 8) := [others => ' '];
      Length : Natural := 0;
      Has_Lo : Boolean := False;
      Has_Hi : Boolean := False;
      Lo, Hi : Real := 0.0;
   end record;
   type Limits is array (1 .. Max_Inputs) of Limit;

   function K (X : Real) return Dual;
   function Grad (V : Real; G : Vector) return Dual;
   function Vars (X : Vector) return Duals;
   function Chain (A : Dual; F, Df : Real) return Dual;
   function "+" (A, B : Dual) return Dual;
   function "-" (A, B : Dual) return Dual;
   function "*" (A, B : Dual) return Dual;
   function "/" (A, B : Dual) return Dual;
   function "+" (A : Dual; B : Real) return Dual;
   function "-" (A : Dual; B : Real) return Dual;
   function "*" (A : Dual; B : Real) return Dual;
   function "/" (A : Dual; B : Real) return Dual;
   function "+" (A : Real; B : Dual) return Dual;
   function "-" (A : Real; B : Dual) return Dual;
   function "*" (A : Real; B : Dual) return Dual;
   function "/" (A : Real; B : Dual) return Dual;
   function Sqrt (A : Dual) return Dual;
   function Sin (A : Dual) return Dual;
   function Cos (A : Dual) return Dual;
   function Exp (A : Dual) return Dual;
   function Ln (A : Dual) return Dual;
   function Pow (A, E : Dual) return Dual;
   function Finite (A : Dual) return Boolean;
   function Above (Name : String; Lo : Real) return Limit;
   function Between (Name : String; Lo, Hi : Real) return Limit;
   procedure Require (Item : Output);
   function Lift (P : Plain_Basis.N.Result) return N.Result;
   function Lift (P : Plain_Bend.N.Result) return N.Result;
   function Lift (P : Plain_Contraction.N.Result) return N.Result;
   function Lift (P : Plain_Diffuser.N.Result) return N.Result;
   function Lift (P : Plain_Entrance.N.Result) return N.Result;
   function Lift (P : Plain_Expansion.N.Result) return N.Result;
   function Lift (P : Plain_Valve.N.Result) return N.Result;
   function Lift (P : Plain_Flow.N.Result) return N.Result;
   function Lift (P : Plain_Nozzle.N.Result) return N.Result;
   function Lift (P : Plain_Orifice.N.Result) return N.Result;
   function Failed (F : Error) return Call_Result;
   function Pre_Check
     (Std : Vector; Lim : Limits; Count : Positive; R : Correlation)
      return Call_Result;
   function Deviation_Of
     (G, U : Vector; Count : Positive; R : Correlation) return Real;
   function Run
     (Plain : N.Result;
      X, U  : Vector;
      Count : Positive;
      Lim   : Limits;
      R     : Correlation;
      F     : Dual;
      Extra : Note := (others => <>)) return Call_Result;
   --  A formula with one seam: Low applies when Q <= C, High above it.
   --  Step is the jump of the value on the seam.
   function Run_Seam
     (Plain     : N.Result;
      X, U      : Vector;
      Count     : Positive;
      Lim       : Limits;
      R         : Correlation;
      Q         : Dual;
      C         : Real;
      Low, High : Dual;
      Step      : Real;
      Seam_Name : String) return Call_Result;

   --  Slopes of the meter functions (see the body).
   type Loss_Parts is record
      Om4, Q, Cb                 : Real;
      Om_B, Q_B, Cb_B, Q_C, Cb_C : Real;
   end record;
   type Coefficient is record
      C : Real;
      G : Vector;
   end record;
   function Beta_Limits
     (D, D_O : Real;
      Third  : Limit := (others => <>);
      Fourth : Limit := (others => <>);
      Fifth  : Limit := (others => <>);
      Sixth  : Limit := (others => <>)) return Limits;
   function Isa_Slopes (D, D_O, Re : Real) return Vector;
   function Long_Radius_Slopes (D, D_O, Re : Real) return Vector;
   function Venturi_Slopes (D, D_O : Real) return Vector;
   function Nozzle_Exp_Slopes (Eps, B, P1, P2, Kp : Real) return Vector;
   function Orifice_Exp_Slopes (D, D_O, P1, P2, Kp : Real) return Vector;
   function Loss_Terms (B, C : Real) return Loss_Parts;
   function Coefficient_Slopes
     (D, D_O, Re : Real; Arrangement : Taps; Small : Boolean) return Vector;
   function Meter_Slopes
     (Instrument : Meter; D, D_O, Re : Real; Small : Boolean)
      return Coefficient;
   function Flow_Slopes
     (Instrument : Meter;
      X          : Vector;
      Mass       : Boolean;
      Small      : Boolean;
      Flow_Value : Real) return Vector;
   function Flow_Call
     (Instrument : Meter;
      Plain      : N.Result;
      Flow_Value : Real;
      Mass       : Boolean;
      Load_Name  : String;
      Inputs     : Vector;
      U          : Vector;
      R          : Correlation) return Call_Result;

   type Output is record
      Available : Boolean := False;
      Nominal   : Real := 0.0;
      Deviation : Real := 0.0;
      Mark      : Note;
      Why       : String (1 .. 64) := [others => ' '];
      Why_Len   : Natural := 0;
   end record;
end Ricemath_Fluid_Fittings.Uncertain;
