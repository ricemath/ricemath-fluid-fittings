package Guide
  with SPARK_Mode => Off
is
   --  The example of docs/ada.md uses text output and IEEE arithmetic.
   --  Output holds the lines that the example prints, joined by LF.
   function Output return String;
end Guide;
