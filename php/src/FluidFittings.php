<?php
// DO NOT EDIT: made by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\FluidFittings;

/** The functions of the C library, as static methods. */
final class FluidFittings
{
    /** valve: Kv from Cv; m^3/h. */
    public static function cvToKv(float $cv): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_cv_to_kv($cv, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** valve: Kv from Cv; m^3/h. */
    public static function cvToKvF32(float $cv): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_cv_to_kv_f32($cv, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** valve: Cv from Kv; US gal/min. */
    public static function kvToCv(float $kv): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_kv_to_cv($kv, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** valve: Cv from Kv; US gal/min. */
    public static function kvToCvF32(float $kv): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_kv_to_cv_f32($kv, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** valve: Kv from K and the pipe diameter; m^3/h. */
    public static function kToKv(float $k, float $d): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_k_to_kv($k, $d, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** valve: Kv from K and the pipe diameter; m^3/h. */
    public static function kToKvF32(float $k, float $d): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_k_to_kv_f32($k, $d, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** valve: K from Kv and the pipe diameter; dimensionless K. */
    public static function kvToK(float $kv, float $d): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_kv_to_k($kv, $d, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** valve: K from Kv and the pipe diameter; dimensionless K. */
    public static function kvToKF32(float $kv, float $d): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_kv_to_k_f32($kv, $d, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** valve: Cv from K and the pipe diameter; US gal/min. */
    public static function kToCv(float $k, float $d): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_k_to_cv($k, $d, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** valve: Cv from K and the pipe diameter; US gal/min. */
    public static function kToCvF32(float $k, float $d): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_k_to_cv_f32($k, $d, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** valve: K from Cv and the pipe diameter; dimensionless K. */
    public static function cvToK(float $cv, float $d): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_cv_to_k($cv, $d, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** valve: K from Cv and the pipe diameter; dimensionless K. */
    public static function cvToKF32(float $cv, float $d): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_cv_to_k_f32($cv, $d, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** basis: K on a new diameter basis; dimensionless K. */
    public static function changeKBasis(float $k1, float $d1, float $d2): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_change_k_basis($k1, $d1, $d2, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** basis: K on a new diameter basis; dimensionless K. */
    public static function changeKBasisF32(float $k1, float $d1, float $d2): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_change_k_basis_f32($k1, $d1, $d2, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** basis: Pressure drop from K, density and velocity; Pa. */
    public static function pressureDrop(float $k, float $rho, float $v): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_pressure_drop($k, $rho, $v, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** basis: Pressure drop from K, density and velocity; Pa. */
    public static function pressureDropF32(float $k, float $rho, float $v): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_pressure_drop_f32($k, $rho, $v, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** basis: K from pressure drop, density and velocity; dimensionless K. */
    public static function kFromPressureDrop(float $dp, float $rho, float $v): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_k_from_pressure_drop($dp, $rho, $v, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** basis: K from pressure drop, density and velocity; dimensionless K. */
    public static function kFromPressureDropF32(float $dp, float $rho, float $v): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_k_from_pressure_drop_f32($dp, $rho, $v, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** expansion: K of a sudden expansion from inlet and outlet diameters; dimensionless K. */
    public static function expansionSudden(float $d1, float $d2): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_expansion_sudden($d1, $d2, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** expansion: K of a sudden expansion from inlet and outlet diameters; dimensionless K. */
    public static function expansionSuddenF32(float $d1, float $d2): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_expansion_sudden_f32($d1, $d2, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** entrance: K of a sharp entrance; dimensionless K. */
    public static function entranceSharp(): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_entrance_sharp(\FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** entrance: K of a sharp entrance; dimensionless K. */
    public static function entranceSharpF32(): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_entrance_sharp_f32(\FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** entrance: K of a normal exit; dimensionless K. */
    public static function exitNormal(): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_exit_normal(\FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** entrance: K of a normal exit; dimensionless K. */
    public static function exitNormalF32(): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_exit_normal_f32(\FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** entrance: K of a rounded entrance; dimensionless K. */
    public static function entranceRounded(float $d, float $rc): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_entrance_rounded($d, $rc, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** entrance: K of a rounded entrance; dimensionless K. */
    public static function entranceRoundedF32(float $d, float $rc): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_entrance_rounded_f32($d, $rc, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** entrance: K of an angled entrance; dimensionless K. The angle is in degrees. */
    public static function entranceAngled(float $angle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_entrance_angled($angle, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** entrance: K of an angled entrance; dimensionless K. The angle is in degrees. */
    public static function entranceAngledF32(float $angle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_entrance_angled_f32($angle, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** entrance: K of a beveled entrance; dimensionless K. The angle is in degrees. */
    public static function entranceBeveled(float $d, float $l, float $angle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_entrance_beveled($d, $l, $angle, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** entrance: K of a beveled entrance; dimensionless K. The angle is in degrees. */
    public static function entranceBeveledF32(float $d, float $l, float $angle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_entrance_beveled_f32($d, $l, $angle, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** entrance: K of an entrance with a protruding pipe; dimensionless K. */
    public static function entranceDistance(float $d, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_entrance_distance($d, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** entrance: K of an entrance with a protruding pipe; dimensionless K. */
    public static function entranceDistanceF32(float $d, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_entrance_distance_f32($d, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** contraction: K of a sudden contraction; dimensionless K. */
    public static function contractionSudden(float $d1, float $d2): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_contraction_sudden($d1, $d2, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** contraction: K of a sudden contraction; dimensionless K. */
    public static function contractionSuddenF32(float $d1, float $d2): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_contraction_sudden_f32($d1, $d2, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** contraction: K of a rounded contraction; dimensionless K. */
    public static function contractionRounded(float $d1, float $d2, float $rc): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_contraction_rounded($d1, $d2, $rc, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** contraction: K of a rounded contraction; dimensionless K. */
    public static function contractionRoundedF32(float $d1, float $d2, float $rc): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_contraction_rounded_f32($d1, $d2, $rc, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** contraction: K of a conical contraction; dimensionless K. The angle is in degrees. */
    public static function contractionConical(float $d1, float $d2, float $angle, float $fd): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_contraction_conical($d1, $d2, $angle, $fd, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** contraction: K of a conical contraction; dimensionless K. The angle is in degrees. */
    public static function contractionConicalF32(float $d1, float $d2, float $angle, float $fd): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_contraction_conical_f32($d1, $d2, $angle, $fd, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** diffuser: K of a conical diffuser; dimensionless K. The angle is in degrees. */
    public static function diffuserConical(float $d1, float $d2, float $angle, float $fd): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_diffuser_conical($d1, $d2, $angle, $fd, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** diffuser: K of a conical diffuser; dimensionless K. The angle is in degrees. */
    public static function diffuserConicalF32(float $d1, float $d2, float $angle, float $fd): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_diffuser_conical_f32($d1, $d2, $angle, $fd, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** bend: K of a rounded bend; dimensionless K. The angle is in degrees. */
    public static function bendRounded(float $d, float $rc, float $angle, float $fd): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_bend_rounded($d, $rc, $angle, $fd, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** bend: K of a rounded bend; dimensionless K. The angle is in degrees. */
    public static function bendRoundedF32(float $d, float $rc, float $angle, float $fd): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_bend_rounded_f32($d, $rc, $angle, $fd, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** bend: K of a miter bend; dimensionless K. The angle is in degrees. */
    public static function bendMiter(float $angle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_bend_miter($angle, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** bend: K of a miter bend; dimensionless K. The angle is in degrees. */
    public static function bendMiterF32(float $angle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_bend_miter_f32($angle, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** orifice: Expansibility of an orifice plate; dimensionless epsilon. */
    public static function orificeExpansibility(float $d, float $dO, float $p1, float $p2, float $kappa): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_orifice_expansibility($d, $dO, $p1, $p2, $kappa, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** orifice: Expansibility of an orifice plate; dimensionless epsilon. */
    public static function orificeExpansibilityF32(float $d, float $dO, float $p1, float $p2, float $kappa): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_orifice_expansibility_f32($d, $dO, $p1, $p2, $kappa, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** orifice: Permanent pressure loss of an orifice plate; Pa. */
    public static function orificePressureLoss(float $d, float $dO, float $c, float $dp): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_orifice_pressure_loss($d, $dO, $c, $dp, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** orifice: Permanent pressure loss of an orifice plate; Pa. */
    public static function orificePressureLossF32(float $d, float $dO, float $c, float $dp): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_orifice_pressure_loss_f32($d, $dO, $c, $dp, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** orifice: Loss coefficient of an orifice plate; dimensionless K. */
    public static function orificeLossCoefficient(float $d, float $dO, float $c): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_orifice_loss_coefficient($d, $dO, $c, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** orifice: Loss coefficient of an orifice plate; dimensionless K. */
    public static function orificeLossCoefficientF32(float $d, float $dO, float $c): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_orifice_loss_coefficient_f32($d, $dO, $c, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** nozzle: Discharge coefficient of an ISA 1932 nozzle; dimensionless C. */
    public static function isa1932NozzleCoefficient(float $d, float $dO, float $reD): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_isa_1932_nozzle_coefficient($d, $dO, $reD, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** nozzle: Discharge coefficient of an ISA 1932 nozzle; dimensionless C. */
    public static function isa1932NozzleCoefficientF32(float $d, float $dO, float $reD): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_isa_1932_nozzle_coefficient_f32($d, $dO, $reD, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** nozzle: Discharge coefficient of a long radius nozzle; dimensionless C. */
    public static function longRadiusNozzleCoefficient(float $d, float $dO, float $reD): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_long_radius_nozzle_coefficient($d, $dO, $reD, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** nozzle: Discharge coefficient of a long radius nozzle; dimensionless C. */
    public static function longRadiusNozzleCoefficientF32(float $d, float $dO, float $reD): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_long_radius_nozzle_coefficient_f32($d, $dO, $reD, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** nozzle: Discharge coefficient of a venturi nozzle; dimensionless C. */
    public static function venturiNozzleCoefficient(float $d, float $dO): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_venturi_nozzle_coefficient($d, $dO, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** nozzle: Discharge coefficient of a venturi nozzle; dimensionless C. */
    public static function venturiNozzleCoefficientF32(float $d, float $dO): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_venturi_nozzle_coefficient_f32($d, $dO, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** nozzle: Expansibility of a nozzle; dimensionless epsilon. */
    public static function nozzleExpansibility(float $d, float $dO, float $p1, float $p2, float $kappa): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_nozzle_expansibility($d, $dO, $p1, $p2, $kappa, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** nozzle: Expansibility of a nozzle; dimensionless epsilon. */
    public static function nozzleExpansibilityF32(float $d, float $dO, float $p1, float $p2, float $kappa): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_nozzle_expansibility_f32($d, $dO, $p1, $p2, $kappa, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** orifice: Discharge coefficient of an orifice plate; dimensionless C. `taps` is 0 (corner), 1 (flange) or 2 (D and D/2). */
    public static function orificeCoefficient(float $d, float $dO, float $reD, Taps $taps): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_orifice_coefficient($d, $dO, $reD, $taps->value, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** orifice: Discharge coefficient of an orifice plate; dimensionless C. `taps` is 0 (corner), 1 (flange) or 2 (D and D/2). */
    public static function orificeCoefficientF32(float $d, float $dO, float $reD, Taps $taps): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_orifice_coefficient_f32($d, $dO, $reD, $taps->value, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** flow: Mass flow of a meter from the pressure difference; kg/s. `meter` is 0 to 5 (`RM_FLUIDFITTINGS_METER_*`). */
    public static function massFlow(Meter $meter, float $d, float $dO, float $dp, float $rho, float $mu, float $epsilon): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_mass_flow($meter->value, $d, $dO, $dp, $rho, $mu, $epsilon, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** flow: Mass flow of a meter from the pressure difference; kg/s. `meter` is 0 to 5 (`RM_FLUIDFITTINGS_METER_*`). */
    public static function massFlowF32(Meter $meter, float $d, float $dO, float $dp, float $rho, float $mu, float $epsilon): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_mass_flow_f32($meter->value, $d, $dO, $dp, $rho, $mu, $epsilon, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** flow: Pressure difference of a meter from the mass flow; Pa. `meter` is 0 to 5 (`RM_FLUIDFITTINGS_METER_*`). */
    public static function differentialPressure(Meter $meter, float $d, float $dO, float $qm, float $rho, float $mu, float $epsilon): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_differential_pressure($meter->value, $d, $dO, $qm, $rho, $mu, $epsilon, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** flow: Pressure difference of a meter from the mass flow; Pa. `meter` is 0 to 5 (`RM_FLUIDFITTINGS_METER_*`). */
    public static function differentialPressureF32(Meter $meter, float $d, float $dO, float $qm, float $rho, float $mu, float $epsilon): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_differential_pressure_f32($meter->value, $d, $dO, $qm, $rho, $mu, $epsilon, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** contraction: K of contraction beveled; dimensionless K. */
    public static function contractionBeveled(float $d1, float $d2, float $l, float $angle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_contraction_beveled($d1, $d2, $l, $angle, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** contraction: K of contraction beveled; dimensionless K. */
    public static function contractionBeveledF32(float $d1, float $d2, float $l, float $angle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_contraction_beveled_f32($d1, $d2, $l, $angle, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** diffuser: K of diffuser curved; dimensionless K. */
    public static function diffuserCurved(float $d1, float $d2, float $l): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_diffuser_curved($d1, $d2, $l, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** diffuser: K of diffuser curved; dimensionless K. */
    public static function diffuserCurvedF32(float $d1, float $d2, float $l): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_diffuser_curved_f32($d1, $d2, $l, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** diffuser: K of diffuser pipe reducer; dimensionless K. */
    public static function diffuserPipeReducer(float $d1, float $d2, float $l, float $fd1, float $fd2): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_diffuser_pipe_reducer($d1, $d2, $l, $fd1, $fd2, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** diffuser: K of diffuser pipe reducer; dimensionless K. */
    public static function diffuserPipeReducerF32(float $d1, float $d2, float $l, float $fd1, float $fd2): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_diffuser_pipe_reducer_f32($d1, $d2, $l, $fd1, $fd2, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** entrance: K of entrance beveled orifice; dimensionless K. */
    public static function entranceBeveledOrifice(float $d, float $dO, float $l, float $angle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_entrance_beveled_orifice($d, $dO, $l, $angle, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** entrance: K of entrance beveled orifice; dimensionless K. */
    public static function entranceBeveledOrificeF32(float $d, float $dO, float $l, float $angle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_entrance_beveled_orifice_f32($d, $dO, $l, $angle, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** orifice: Discharge coefficient of a quarter-circle orifice; dimensionless C. */
    public static function orificeQuarterCircleCoefficient(float $d, float $dO): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_orifice_quarter_circle_coefficient($d, $dO, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** orifice: Discharge coefficient of a quarter-circle orifice; dimensionless C. */
    public static function orificeQuarterCircleCoefficientF32(float $d, float $dO): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_orifice_quarter_circle_coefficient_f32($d, $dO, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** orifice: Discharge coefficient of an orifice plate from its loss coefficient; dimensionless C. */
    public static function orificeCoefficientFromLoss(float $d, float $dO, float $k): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_orifice_coefficient_from_loss($d, $dO, $k, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** orifice: Discharge coefficient of an orifice plate from its loss coefficient; dimensionless C. */
    public static function orificeCoefficientFromLossF32(float $d, float $dO, float $k): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_orifice_coefficient_from_loss_f32($d, $dO, $k, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return $out->cdata;
    }

    /** Fixed functions: The kind of a status code (`code & 255`). */
    public static function errorKind(int $code): int
    {
        $ffi = Native::ffi();

        return $ffi->rm_fluidfittings_error_kind($code);
    }

    /** Fixed functions: The name of the kind of a status code, as a static C string. */
    public static function errorKindName(int $code): string
    {
        $ffi = Native::ffi();

        return \FFI::string($ffi->rm_fluidfittings_error_kind_name($code));
    }

    /** Fixed functions: The version of the core crate, as a static C string. */
    public static function version(): string
    {
        $ffi = Native::ffi();

        return \FFI::string($ffi->rm_fluidfittings_version());
    }

    /** The static text of a note (0 gives "no issue"). */
    public static function noteText(int $note): string
    {
        $ffi = Native::ffi();

        return \FFI::string($ffi->rm_fluid_fittings_note_text($note));
    }

    /** The static text of a note (0 gives "no issue"). Gives the gradient too. */
    public static function changeKBasisPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_change_k_basis_propagate(Native::vector($ffi, $values, 3), Native::vector($ffi, $stdDevs, 3), Native::matrix($ffi, $corr, 3), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['k1', 'd1', 'd2']);
    }

    /** The static text of a note (0 gives "no issue"). Gives the gradient too. */
    public static function pressureDropPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_pressure_drop_propagate(Native::vector($ffi, $values, 3), Native::vector($ffi, $stdDevs, 3), Native::matrix($ffi, $corr, 3), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['k', 'rho', 'v']);
    }

    /** The static text of a note (0 gives "no issue"). Gives the gradient too. */
    public static function kFromPressureDropPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_k_from_pressure_drop_propagate(Native::vector($ffi, $values, 3), Native::vector($ffi, $stdDevs, 3), Native::matrix($ffi, $corr, 3), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['dp', 'rho', 'v']);
    }

    /** orifice_coefficient: taps (0 corner, 1 flange, 2 D and D/2) follows std_dev. Gives the gradient too. */
    public static function orificeCoefficientPropagate(Taps $taps, array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_orifice_coefficient_propagate(Native::vector($ffi, $values, 3), Native::vector($ffi, $stdDevs, 3), $taps->value, Native::matrix($ffi, $corr, 3), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d', 'd_o', 're_d']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function massFlowPropagate(Meter $meter, array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[6]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_mass_flow_propagate($meter->value, Native::vector($ffi, $values, 6), Native::vector($ffi, $stdDevs, 6), Native::matrix($ffi, $corr, 6), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d', 'd_o', 'dp', 'rho', 'mu', 'epsilon']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function differentialPressurePropagate(Meter $meter, array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[6]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_differential_pressure_propagate($meter->value, Native::vector($ffi, $values, 6), Native::vector($ffi, $stdDevs, 6), Native::matrix($ffi, $corr, 6), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d', 'd_o', 'qm', 'rho', 'mu', 'epsilon']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function orificeExpansibilityPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[5]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_orifice_expansibility_propagate(Native::vector($ffi, $values, 5), Native::vector($ffi, $stdDevs, 5), Native::matrix($ffi, $corr, 5), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d', 'd_o', 'p1', 'p2', 'kappa']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function orificePressureLossPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[4]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_orifice_pressure_loss_propagate(Native::vector($ffi, $values, 4), Native::vector($ffi, $stdDevs, 4), Native::matrix($ffi, $corr, 4), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d', 'd_o', 'c', 'dp']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function orificeLossCoefficientPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_orifice_loss_coefficient_propagate(Native::vector($ffi, $values, 3), Native::vector($ffi, $stdDevs, 3), Native::matrix($ffi, $corr, 3), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d', 'd_o', 'c']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function orificeQuarterCircleCoefficientPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_orifice_quarter_circle_coefficient_propagate(Native::vector($ffi, $values, 2), Native::vector($ffi, $stdDevs, 2), Native::matrix($ffi, $corr, 2), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d', 'd_o']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function orificeCoefficientFromLossPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_orifice_coefficient_from_loss_propagate(Native::vector($ffi, $values, 3), Native::vector($ffi, $stdDevs, 3), Native::matrix($ffi, $corr, 3), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d', 'd_o', 'k']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function bendRoundedPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[4]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_bend_rounded_propagate(Native::vector($ffi, $values, 4), Native::vector($ffi, $stdDevs, 4), Native::matrix($ffi, $corr, 4), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d', 'rc', 'angle', 'fd']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function bendMiterPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[1]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_bend_miter_propagate(Native::vector($ffi, $values, 1), Native::vector($ffi, $stdDevs, 1), Native::matrix($ffi, $corr, 1), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['angle']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function contractionSuddenPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_contraction_sudden_propagate(Native::vector($ffi, $values, 2), Native::vector($ffi, $stdDevs, 2), Native::matrix($ffi, $corr, 2), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d1', 'd2']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function contractionRoundedPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_contraction_rounded_propagate(Native::vector($ffi, $values, 3), Native::vector($ffi, $stdDevs, 3), Native::matrix($ffi, $corr, 3), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d1', 'd2', 'rc']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function contractionConicalPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[4]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_contraction_conical_propagate(Native::vector($ffi, $values, 4), Native::vector($ffi, $stdDevs, 4), Native::matrix($ffi, $corr, 4), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d1', 'd2', 'angle', 'fd']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function contractionBeveledPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[4]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_contraction_beveled_propagate(Native::vector($ffi, $values, 4), Native::vector($ffi, $stdDevs, 4), Native::matrix($ffi, $corr, 4), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d1', 'd2', 'l', 'angle']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function diffuserConicalPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[4]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_diffuser_conical_propagate(Native::vector($ffi, $values, 4), Native::vector($ffi, $stdDevs, 4), Native::matrix($ffi, $corr, 4), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d1', 'd2', 'angle', 'fd']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function diffuserCurvedPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_diffuser_curved_propagate(Native::vector($ffi, $values, 3), Native::vector($ffi, $stdDevs, 3), Native::matrix($ffi, $corr, 3), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d1', 'd2', 'l']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function diffuserPipeReducerPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[5]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_diffuser_pipe_reducer_propagate(Native::vector($ffi, $values, 5), Native::vector($ffi, $stdDevs, 5), Native::matrix($ffi, $corr, 5), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d1', 'd2', 'l', 'fd1', 'fd2']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function entranceRoundedPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_entrance_rounded_propagate(Native::vector($ffi, $values, 2), Native::vector($ffi, $stdDevs, 2), Native::matrix($ffi, $corr, 2), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d', 'rc']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function entranceAngledPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[1]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_entrance_angled_propagate(Native::vector($ffi, $values, 1), Native::vector($ffi, $stdDevs, 1), Native::matrix($ffi, $corr, 1), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['angle']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function entranceBeveledPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_entrance_beveled_propagate(Native::vector($ffi, $values, 3), Native::vector($ffi, $stdDevs, 3), Native::matrix($ffi, $corr, 3), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d', 'l', 'angle']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function entranceBeveledOrificePropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[4]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_entrance_beveled_orifice_propagate(Native::vector($ffi, $values, 4), Native::vector($ffi, $stdDevs, 4), Native::matrix($ffi, $corr, 4), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d', 'd_o', 'l', 'angle']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function entranceDistancePropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_entrance_distance_propagate(Native::vector($ffi, $values, 2), Native::vector($ffi, $stdDevs, 2), Native::matrix($ffi, $corr, 2), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d', 't']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function expansionSuddenPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_expansion_sudden_propagate(Native::vector($ffi, $values, 2), Native::vector($ffi, $stdDevs, 2), Native::matrix($ffi, $corr, 2), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d1', 'd2']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function isa1932NozzleCoefficientPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_isa_1932_nozzle_coefficient_propagate(Native::vector($ffi, $values, 3), Native::vector($ffi, $stdDevs, 3), Native::matrix($ffi, $corr, 3), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d', 'd_o', 're_d']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function longRadiusNozzleCoefficientPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_long_radius_nozzle_coefficient_propagate(Native::vector($ffi, $values, 3), Native::vector($ffi, $stdDevs, 3), Native::matrix($ffi, $corr, 3), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d', 'd_o', 're_d']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function venturiNozzleCoefficientPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_venturi_nozzle_coefficient_propagate(Native::vector($ffi, $values, 2), Native::vector($ffi, $stdDevs, 2), Native::matrix($ffi, $corr, 2), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d', 'd_o']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function nozzleExpansibilityPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[5]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_nozzle_expansibility_propagate(Native::vector($ffi, $values, 5), Native::vector($ffi, $stdDevs, 5), Native::matrix($ffi, $corr, 5), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['d', 'd_o', 'p1', 'p2', 'kappa']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function cvToKvPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[1]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_cv_to_kv_propagate(Native::vector($ffi, $values, 1), Native::vector($ffi, $stdDevs, 1), Native::matrix($ffi, $corr, 1), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['cv']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function kvToCvPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[1]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_kv_to_cv_propagate(Native::vector($ffi, $values, 1), Native::vector($ffi, $stdDevs, 1), Native::matrix($ffi, $corr, 1), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['kv']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function kToKvPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_k_to_kv_propagate(Native::vector($ffi, $values, 2), Native::vector($ffi, $stdDevs, 2), Native::matrix($ffi, $corr, 2), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['k', 'd']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function kvToKPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_kv_to_k_propagate(Native::vector($ffi, $values, 2), Native::vector($ffi, $stdDevs, 2), Native::matrix($ffi, $corr, 2), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['kv', 'd']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function kToCvPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_k_to_cv_propagate(Native::vector($ffi, $values, 2), Native::vector($ffi, $stdDevs, 2), Native::matrix($ffi, $corr, 2), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['k', 'd']);
    }

    /** mass_flow and differential_pressure: meter (0 to 5) comes first, as in the plain call. Gives the gradient too. */
    public static function cvToKPropagate(array $values, array $stdDevs, ?array $corr = null): PropagateResult
    {
        $ffi = Native::ffi();
        $outValue = $ffi->new('double');
        $outStdDev = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[2]');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluidfittings_cv_to_k_propagate(Native::vector($ffi, $values, 2), Native::vector($ffi, $stdDevs, 2), Native::matrix($ffi, $corr, 2), \FFI::addr($outValue), \FFI::addr($outStdDev), \FFI::addr($note), $grad, \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::propagateResult($outValue, $outStdDev, $note, $grad,
            ['cv', 'd']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function cvToKvMeasured(Measured $cv): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_cv_to_kv_u(Native::measured($ffi, 'rm_measured', $cv), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['cv']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function cvToKvF32Measured(Measured $cv): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_cv_to_kv_f32_u(Native::measured($ffi, 'rm_measured_f32', $cv), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['cv']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function kvToCvMeasured(Measured $kv): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_kv_to_cv_u(Native::measured($ffi, 'rm_measured', $kv), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['kv']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function kvToCvF32Measured(Measured $kv): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_kv_to_cv_f32_u(Native::measured($ffi, 'rm_measured_f32', $kv), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['kv']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function kToKvMeasured(Measured $k, Measured $d): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_k_to_kv_u(Native::measured($ffi, 'rm_measured', $k), Native::measured($ffi, 'rm_measured', $d), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['k', 'd']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function kToKvF32Measured(Measured $k, Measured $d): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_k_to_kv_f32_u(Native::measured($ffi, 'rm_measured_f32', $k), Native::measured($ffi, 'rm_measured_f32', $d), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['k', 'd']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function kvToKMeasured(Measured $kv, Measured $d): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_kv_to_k_u(Native::measured($ffi, 'rm_measured', $kv), Native::measured($ffi, 'rm_measured', $d), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['kv', 'd']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function kvToKF32Measured(Measured $kv, Measured $d): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_kv_to_k_f32_u(Native::measured($ffi, 'rm_measured_f32', $kv), Native::measured($ffi, 'rm_measured_f32', $d), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['kv', 'd']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function kToCvMeasured(Measured $k, Measured $d): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_k_to_cv_u(Native::measured($ffi, 'rm_measured', $k), Native::measured($ffi, 'rm_measured', $d), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['k', 'd']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function kToCvF32Measured(Measured $k, Measured $d): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_k_to_cv_f32_u(Native::measured($ffi, 'rm_measured_f32', $k), Native::measured($ffi, 'rm_measured_f32', $d), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['k', 'd']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function cvToKMeasured(Measured $cv, Measured $d): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_cv_to_k_u(Native::measured($ffi, 'rm_measured', $cv), Native::measured($ffi, 'rm_measured', $d), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['cv', 'd']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function cvToKF32Measured(Measured $cv, Measured $d): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_cv_to_k_f32_u(Native::measured($ffi, 'rm_measured_f32', $cv), Native::measured($ffi, 'rm_measured_f32', $d), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['cv', 'd']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function changeKBasisMeasured(Measured $k1, Measured $d1, Measured $d2): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_change_k_basis_u(Native::measured($ffi, 'rm_measured', $k1), Native::measured($ffi, 'rm_measured', $d1), Native::measured($ffi, 'rm_measured', $d2), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['k1', 'd1', 'd2']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function changeKBasisF32Measured(Measured $k1, Measured $d1, Measured $d2): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_change_k_basis_f32_u(Native::measured($ffi, 'rm_measured_f32', $k1), Native::measured($ffi, 'rm_measured_f32', $d1), Native::measured($ffi, 'rm_measured_f32', $d2), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['k1', 'd1', 'd2']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function pressureDropMeasured(Measured $k, Measured $rho, Measured $v): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_pressure_drop_u(Native::measured($ffi, 'rm_measured', $k), Native::measured($ffi, 'rm_measured', $rho), Native::measured($ffi, 'rm_measured', $v), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['k', 'rho', 'v']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function pressureDropF32Measured(Measured $k, Measured $rho, Measured $v): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_pressure_drop_f32_u(Native::measured($ffi, 'rm_measured_f32', $k), Native::measured($ffi, 'rm_measured_f32', $rho), Native::measured($ffi, 'rm_measured_f32', $v), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['k', 'rho', 'v']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function kFromPressureDropMeasured(Measured $dp, Measured $rho, Measured $v): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_k_from_pressure_drop_u(Native::measured($ffi, 'rm_measured', $dp), Native::measured($ffi, 'rm_measured', $rho), Native::measured($ffi, 'rm_measured', $v), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['dp', 'rho', 'v']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function kFromPressureDropF32Measured(Measured $dp, Measured $rho, Measured $v): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_k_from_pressure_drop_f32_u(Native::measured($ffi, 'rm_measured_f32', $dp), Native::measured($ffi, 'rm_measured_f32', $rho), Native::measured($ffi, 'rm_measured_f32', $v), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['dp', 'rho', 'v']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function expansionSuddenMeasured(Measured $d1, Measured $d2): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_expansion_sudden_u(Native::measured($ffi, 'rm_measured', $d1), Native::measured($ffi, 'rm_measured', $d2), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d1', 'd2']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function expansionSuddenF32Measured(Measured $d1, Measured $d2): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_expansion_sudden_f32_u(Native::measured($ffi, 'rm_measured_f32', $d1), Native::measured($ffi, 'rm_measured_f32', $d2), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d1', 'd2']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function entranceRoundedMeasured(Measured $d, Measured $rc): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_entrance_rounded_u(Native::measured($ffi, 'rm_measured', $d), Native::measured($ffi, 'rm_measured', $rc), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'rc']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function entranceRoundedF32Measured(Measured $d, Measured $rc): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_entrance_rounded_f32_u(Native::measured($ffi, 'rm_measured_f32', $d), Native::measured($ffi, 'rm_measured_f32', $rc), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'rc']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function entranceAngledMeasured(Measured $angle): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_entrance_angled_u(Native::measured($ffi, 'rm_measured', $angle), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['angle']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function entranceAngledF32Measured(Measured $angle): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_entrance_angled_f32_u(Native::measured($ffi, 'rm_measured_f32', $angle), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['angle']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function entranceBeveledMeasured(Measured $d, Measured $l, Measured $angle): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_entrance_beveled_u(Native::measured($ffi, 'rm_measured', $d), Native::measured($ffi, 'rm_measured', $l), Native::measured($ffi, 'rm_measured', $angle), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'l', 'angle']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function entranceBeveledF32Measured(Measured $d, Measured $l, Measured $angle): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_entrance_beveled_f32_u(Native::measured($ffi, 'rm_measured_f32', $d), Native::measured($ffi, 'rm_measured_f32', $l), Native::measured($ffi, 'rm_measured_f32', $angle), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'l', 'angle']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function entranceBeveledOrificeMeasured(Measured $d, Measured $dO, Measured $l, Measured $angle): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_entrance_beveled_orifice_u(Native::measured($ffi, 'rm_measured', $d), Native::measured($ffi, 'rm_measured', $dO), Native::measured($ffi, 'rm_measured', $l), Native::measured($ffi, 'rm_measured', $angle), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o', 'l', 'angle']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function entranceBeveledOrificeF32Measured(Measured $d, Measured $dO, Measured $l, Measured $angle): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_entrance_beveled_orifice_f32_u(Native::measured($ffi, 'rm_measured_f32', $d), Native::measured($ffi, 'rm_measured_f32', $dO), Native::measured($ffi, 'rm_measured_f32', $l), Native::measured($ffi, 'rm_measured_f32', $angle), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o', 'l', 'angle']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function entranceDistanceMeasured(Measured $d, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_entrance_distance_u(Native::measured($ffi, 'rm_measured', $d), Native::measured($ffi, 'rm_measured', $t), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 't']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function entranceDistanceF32Measured(Measured $d, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_entrance_distance_f32_u(Native::measured($ffi, 'rm_measured_f32', $d), Native::measured($ffi, 'rm_measured_f32', $t), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 't']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function contractionSuddenMeasured(Measured $d1, Measured $d2): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_contraction_sudden_u(Native::measured($ffi, 'rm_measured', $d1), Native::measured($ffi, 'rm_measured', $d2), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d1', 'd2']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function contractionSuddenF32Measured(Measured $d1, Measured $d2): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_contraction_sudden_f32_u(Native::measured($ffi, 'rm_measured_f32', $d1), Native::measured($ffi, 'rm_measured_f32', $d2), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d1', 'd2']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function contractionRoundedMeasured(Measured $d1, Measured $d2, Measured $rc): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_contraction_rounded_u(Native::measured($ffi, 'rm_measured', $d1), Native::measured($ffi, 'rm_measured', $d2), Native::measured($ffi, 'rm_measured', $rc), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d1', 'd2', 'rc']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function contractionRoundedF32Measured(Measured $d1, Measured $d2, Measured $rc): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_contraction_rounded_f32_u(Native::measured($ffi, 'rm_measured_f32', $d1), Native::measured($ffi, 'rm_measured_f32', $d2), Native::measured($ffi, 'rm_measured_f32', $rc), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d1', 'd2', 'rc']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function contractionConicalMeasured(Measured $d1, Measured $d2, Measured $angle, Measured $fd): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_contraction_conical_u(Native::measured($ffi, 'rm_measured', $d1), Native::measured($ffi, 'rm_measured', $d2), Native::measured($ffi, 'rm_measured', $angle), Native::measured($ffi, 'rm_measured', $fd), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d1', 'd2', 'angle', 'fd']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function contractionConicalF32Measured(Measured $d1, Measured $d2, Measured $angle, Measured $fd): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_contraction_conical_f32_u(Native::measured($ffi, 'rm_measured_f32', $d1), Native::measured($ffi, 'rm_measured_f32', $d2), Native::measured($ffi, 'rm_measured_f32', $angle), Native::measured($ffi, 'rm_measured_f32', $fd), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d1', 'd2', 'angle', 'fd']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function contractionBeveledMeasured(Measured $d1, Measured $d2, Measured $l, Measured $angle): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_contraction_beveled_u(Native::measured($ffi, 'rm_measured', $d1), Native::measured($ffi, 'rm_measured', $d2), Native::measured($ffi, 'rm_measured', $l), Native::measured($ffi, 'rm_measured', $angle), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d1', 'd2', 'l', 'angle']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function contractionBeveledF32Measured(Measured $d1, Measured $d2, Measured $l, Measured $angle): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_contraction_beveled_f32_u(Native::measured($ffi, 'rm_measured_f32', $d1), Native::measured($ffi, 'rm_measured_f32', $d2), Native::measured($ffi, 'rm_measured_f32', $l), Native::measured($ffi, 'rm_measured_f32', $angle), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d1', 'd2', 'l', 'angle']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function bendRoundedMeasured(Measured $d, Measured $rc, Measured $angle, Measured $fd): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_bend_rounded_u(Native::measured($ffi, 'rm_measured', $d), Native::measured($ffi, 'rm_measured', $rc), Native::measured($ffi, 'rm_measured', $angle), Native::measured($ffi, 'rm_measured', $fd), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'rc', 'angle', 'fd']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function bendRoundedF32Measured(Measured $d, Measured $rc, Measured $angle, Measured $fd): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_bend_rounded_f32_u(Native::measured($ffi, 'rm_measured_f32', $d), Native::measured($ffi, 'rm_measured_f32', $rc), Native::measured($ffi, 'rm_measured_f32', $angle), Native::measured($ffi, 'rm_measured_f32', $fd), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'rc', 'angle', 'fd']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function bendMiterMeasured(Measured $angle): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_bend_miter_u(Native::measured($ffi, 'rm_measured', $angle), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['angle']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function bendMiterF32Measured(Measured $angle): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_bend_miter_f32_u(Native::measured($ffi, 'rm_measured_f32', $angle), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['angle']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function diffuserConicalMeasured(Measured $d1, Measured $d2, Measured $angle, Measured $fd): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_diffuser_conical_u(Native::measured($ffi, 'rm_measured', $d1), Native::measured($ffi, 'rm_measured', $d2), Native::measured($ffi, 'rm_measured', $angle), Native::measured($ffi, 'rm_measured', $fd), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d1', 'd2', 'angle', 'fd']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function diffuserConicalF32Measured(Measured $d1, Measured $d2, Measured $angle, Measured $fd): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_diffuser_conical_f32_u(Native::measured($ffi, 'rm_measured_f32', $d1), Native::measured($ffi, 'rm_measured_f32', $d2), Native::measured($ffi, 'rm_measured_f32', $angle), Native::measured($ffi, 'rm_measured_f32', $fd), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d1', 'd2', 'angle', 'fd']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function diffuserCurvedMeasured(Measured $d1, Measured $d2, Measured $l): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_diffuser_curved_u(Native::measured($ffi, 'rm_measured', $d1), Native::measured($ffi, 'rm_measured', $d2), Native::measured($ffi, 'rm_measured', $l), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d1', 'd2', 'l']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function diffuserCurvedF32Measured(Measured $d1, Measured $d2, Measured $l): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_diffuser_curved_f32_u(Native::measured($ffi, 'rm_measured_f32', $d1), Native::measured($ffi, 'rm_measured_f32', $d2), Native::measured($ffi, 'rm_measured_f32', $l), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d1', 'd2', 'l']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function diffuserPipeReducerMeasured(Measured $d1, Measured $d2, Measured $l, Measured $fd1, Measured $fd2): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_diffuser_pipe_reducer_u(Native::measured($ffi, 'rm_measured', $d1), Native::measured($ffi, 'rm_measured', $d2), Native::measured($ffi, 'rm_measured', $l), Native::measured($ffi, 'rm_measured', $fd1), Native::measured($ffi, 'rm_measured', $fd2), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d1', 'd2', 'l', 'fd1', 'fd2']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function diffuserPipeReducerF32Measured(Measured $d1, Measured $d2, Measured $l, Measured $fd1, Measured $fd2): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_diffuser_pipe_reducer_f32_u(Native::measured($ffi, 'rm_measured_f32', $d1), Native::measured($ffi, 'rm_measured_f32', $d2), Native::measured($ffi, 'rm_measured_f32', $l), Native::measured($ffi, 'rm_measured_f32', $fd1), Native::measured($ffi, 'rm_measured_f32', $fd2), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d1', 'd2', 'l', 'fd1', 'fd2']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function isa1932NozzleCoefficientMeasured(Measured $d, Measured $dO, Measured $reD): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_isa_1932_nozzle_coefficient_u(Native::measured($ffi, 'rm_measured', $d), Native::measured($ffi, 'rm_measured', $dO), Native::measured($ffi, 'rm_measured', $reD), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o', 're_d']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function isa1932NozzleCoefficientF32Measured(Measured $d, Measured $dO, Measured $reD): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_isa_1932_nozzle_coefficient_f32_u(Native::measured($ffi, 'rm_measured_f32', $d), Native::measured($ffi, 'rm_measured_f32', $dO), Native::measured($ffi, 'rm_measured_f32', $reD), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o', 're_d']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function longRadiusNozzleCoefficientMeasured(Measured $d, Measured $dO, Measured $reD): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_long_radius_nozzle_coefficient_u(Native::measured($ffi, 'rm_measured', $d), Native::measured($ffi, 'rm_measured', $dO), Native::measured($ffi, 'rm_measured', $reD), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o', 're_d']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function longRadiusNozzleCoefficientF32Measured(Measured $d, Measured $dO, Measured $reD): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_long_radius_nozzle_coefficient_f32_u(Native::measured($ffi, 'rm_measured_f32', $d), Native::measured($ffi, 'rm_measured_f32', $dO), Native::measured($ffi, 'rm_measured_f32', $reD), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o', 're_d']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function venturiNozzleCoefficientMeasured(Measured $d, Measured $dO): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_venturi_nozzle_coefficient_u(Native::measured($ffi, 'rm_measured', $d), Native::measured($ffi, 'rm_measured', $dO), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function venturiNozzleCoefficientF32Measured(Measured $d, Measured $dO): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_venturi_nozzle_coefficient_f32_u(Native::measured($ffi, 'rm_measured_f32', $d), Native::measured($ffi, 'rm_measured_f32', $dO), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function nozzleExpansibilityMeasured(Measured $d, Measured $dO, Measured $p1, Measured $p2, Measured $kappa): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_nozzle_expansibility_u(Native::measured($ffi, 'rm_measured', $d), Native::measured($ffi, 'rm_measured', $dO), Native::measured($ffi, 'rm_measured', $p1), Native::measured($ffi, 'rm_measured', $p2), Native::measured($ffi, 'rm_measured', $kappa), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o', 'p1', 'p2', 'kappa']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function nozzleExpansibilityF32Measured(Measured $d, Measured $dO, Measured $p1, Measured $p2, Measured $kappa): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_nozzle_expansibility_f32_u(Native::measured($ffi, 'rm_measured_f32', $d), Native::measured($ffi, 'rm_measured_f32', $dO), Native::measured($ffi, 'rm_measured_f32', $p1), Native::measured($ffi, 'rm_measured_f32', $p2), Native::measured($ffi, 'rm_measured_f32', $kappa), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o', 'p1', 'p2', 'kappa']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function orificeExpansibilityMeasured(Measured $d, Measured $dO, Measured $p1, Measured $p2, Measured $kappa): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_orifice_expansibility_u(Native::measured($ffi, 'rm_measured', $d), Native::measured($ffi, 'rm_measured', $dO), Native::measured($ffi, 'rm_measured', $p1), Native::measured($ffi, 'rm_measured', $p2), Native::measured($ffi, 'rm_measured', $kappa), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o', 'p1', 'p2', 'kappa']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function orificeExpansibilityF32Measured(Measured $d, Measured $dO, Measured $p1, Measured $p2, Measured $kappa): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_orifice_expansibility_f32_u(Native::measured($ffi, 'rm_measured_f32', $d), Native::measured($ffi, 'rm_measured_f32', $dO), Native::measured($ffi, 'rm_measured_f32', $p1), Native::measured($ffi, 'rm_measured_f32', $p2), Native::measured($ffi, 'rm_measured_f32', $kappa), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o', 'p1', 'p2', 'kappa']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function orificePressureLossMeasured(Measured $d, Measured $dO, Measured $c, Measured $dp): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_orifice_pressure_loss_u(Native::measured($ffi, 'rm_measured', $d), Native::measured($ffi, 'rm_measured', $dO), Native::measured($ffi, 'rm_measured', $c), Native::measured($ffi, 'rm_measured', $dp), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o', 'c', 'dp']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function orificePressureLossF32Measured(Measured $d, Measured $dO, Measured $c, Measured $dp): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_orifice_pressure_loss_f32_u(Native::measured($ffi, 'rm_measured_f32', $d), Native::measured($ffi, 'rm_measured_f32', $dO), Native::measured($ffi, 'rm_measured_f32', $c), Native::measured($ffi, 'rm_measured_f32', $dp), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o', 'c', 'dp']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function orificeLossCoefficientMeasured(Measured $d, Measured $dO, Measured $c): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_orifice_loss_coefficient_u(Native::measured($ffi, 'rm_measured', $d), Native::measured($ffi, 'rm_measured', $dO), Native::measured($ffi, 'rm_measured', $c), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o', 'c']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function orificeLossCoefficientF32Measured(Measured $d, Measured $dO, Measured $c): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_orifice_loss_coefficient_f32_u(Native::measured($ffi, 'rm_measured_f32', $d), Native::measured($ffi, 'rm_measured_f32', $dO), Native::measured($ffi, 'rm_measured_f32', $c), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o', 'c']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function orificeQuarterCircleCoefficientMeasured(Measured $d, Measured $dO): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_orifice_quarter_circle_coefficient_u(Native::measured($ffi, 'rm_measured', $d), Native::measured($ffi, 'rm_measured', $dO), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function orificeQuarterCircleCoefficientF32Measured(Measured $d, Measured $dO): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_orifice_quarter_circle_coefficient_f32_u(Native::measured($ffi, 'rm_measured_f32', $d), Native::measured($ffi, 'rm_measured_f32', $dO), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function orificeCoefficientFromLossMeasured(Measured $d, Measured $dO, Measured $k): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_orifice_coefficient_from_loss_u(Native::measured($ffi, 'rm_measured', $d), Native::measured($ffi, 'rm_measured', $dO), Native::measured($ffi, 'rm_measured', $k), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o', 'k']);
    }

    /** Measured calls: each real input is an rm_measured, the result is rm_measured_out (rm_measured_out_f32 for _f32_u); the other arguments keep the plain order; detail is last. The inputs carry a standard deviation. */
    public static function orificeCoefficientFromLossF32Measured(Measured $d, Measured $dO, Measured $k): MeasuredResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_fluidfittings_error_detail');
        $status = $ffi->rm_fluid_fittings_orifice_coefficient_from_loss_f32_u(Native::measured($ffi, 'rm_measured_f32', $d), Native::measured($ffi, 'rm_measured_f32', $dO), Native::measured($ffi, 'rm_measured_f32', $k), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return Native::measuredResult($out, ['d', 'd_o', 'k']);
    }
}
