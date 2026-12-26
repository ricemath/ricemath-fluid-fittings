//! Replay generated fixture inputs through the C ABI and the Rust core.
#[cfg(test)]
mod tests {
    use core::ptr;
    use ricemath_fluid_fittings::{self as core_crate, Error, Float, Meter, Taps};
    use ricemath_fluid_fittings_capi::{self as ffi, RmFluidfittingsErrorDetail as Detail};
    use std::collections::BTreeMap;
    use std::time::Instant;

    const COLUMNS: &str =
        "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\tscale\tk\tx\tmono\tgroup";
    const ZERO: Detail = Detail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };

    const JUNK: Detail = Detail {
        code: -7,
        set: u32::MAX,
        expected: 11,
        found: 12,
        index: 13,
        expected_value: 14.0,
        found_value: 15.0,
        field: [1; 32],
        reason: [2; 128],
    };

    trait Bits: Float {
        fn bits(self) -> u64;
    }
    impl Bits for f64 {
        fn bits(self) -> u64 {
            self.to_bits()
        }
    }
    impl Bits for f32 {
        fn bits(self) -> u64 {
            u64::from(self.to_bits())
        }
    }

    #[derive(Debug)]
    struct Row<'a> {
        function: &'a str,
        args: Vec<f64>,
        error: &'a str,
    }

    /// Names that docs/withdrawn.txt lists whole (no `[meters]` part).
    fn withdrawn_names() -> Vec<&'static str> {
        include_str!("../../docs/withdrawn.txt")
            .lines()
            .filter_map(|line| line.split('\t').next())
            .filter(|name| !name.is_empty() && !name.contains('['))
            .collect()
    }

    /// A function that docs/withdrawn.txt names, or a meter call for a withdrawn nozzle.
    fn is_withdrawn(function: &str, first: Option<f64>) -> bool {
        withdrawn_names().contains(&function)
            || (matches!(function, "mass_flow" | "differential_pressure")
                && first.is_some_and(|meter| (3.0..=5.0).contains(&meter)))
    }

    fn active_arguments() -> Vec<(&'static str, &'static [&'static str])> {
        let names = withdrawn_names();
        ARGUMENTS
            .iter()
            .copied()
            .filter(|(name, _)| !names.contains(name))
            .collect()
    }

    fn rows(text: &str) -> impl Iterator<Item = Row<'_>> {
        let mut lines = text.lines().filter(|line| !line.starts_with('#'));
        assert_eq!(lines.next(), Some(COLUMNS), "fixture column line");
        lines.filter_map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 15, "bad fixture row: {line}");
            let args: Vec<f64> = fields[1..8]
                .iter()
                .filter(|&&v| v != "-")
                .map(|v| v.parse::<f64>().unwrap())
                .collect();
            if is_withdrawn(fields[0], args.first().copied()) {
                return None;
            }
            Some(Row {
                function: fields[0],
                args,
                error: fields[8],
            })
        })
    }

    fn code(value: f64) -> i32 {
        assert_eq!(
            value.fract().to_bits(),
            0.0_f64.to_bits(),
            "nonintegral code"
        );
        // Parsing the integral decimal representation also checks the i32 range.
        value.to_string().parse().unwrap()
    }

    fn compare<T: Bits>(
        row: &Row<'_>,
        names: &[&str],
        result: Result<T, Error>,
        mut call: impl FnMut(*mut T, *mut Detail) -> i32,
    ) -> (bool, Vec<String>) {
        if row.error == "null-out" {
            let expected_code = 4 + 256 * (i32::try_from(names.len()).unwrap() + 1);
            let mut expected = ZERO;
            expected.code = expected_code;
            for (dst, byte) in expected.field.iter_mut().zip(b"out") {
                *dst = core::ffi::c_char::from_ne_bytes([*byte]);
            }
            for (dst, byte) in expected.reason.iter_mut().zip(b"the pointer is null") {
                *dst = core::ffi::c_char::from_ne_bytes([*byte]);
            }
            let mut detail = JUNK;
            assert_eq!(call(ptr::null_mut(), &raw mut detail), expected_code);
            assert_eq!(detail, expected, "{row:?}");
            assert_eq!(call(ptr::null_mut(), ptr::null_mut()), expected_code);
            return (true, Vec::new());
        }
        if let Some(name) = row.error.strip_prefix("check:") {
            assert!(
                matches!(result, Err(Error::InvalidInput { name: actual, .. })
                if actual == name),
                "{row:?}: core result {result:?}"
            );
        }
        let marker = T::from_f64(-12345.0);
        let mut out = marker;
        let mut detail = JUNK;
        let status = call(&raw mut out, &raw mut detail);
        let (expected_code, expected_out, expected_detail) = match result {
            Ok(value) => (0, value, ZERO),
            Err(ref error) => (
                ffi::error_code(error, names),
                marker,
                ffi::fault_of(error, names).detail(),
            ),
        };
        let mut failures = Vec::new();
        if status != expected_code {
            failures.push(format!("code {status}, expected {expected_code}"));
        }
        if out.bits() != expected_out.bits() {
            failures.push(format!(
                "bits {:x}, expected {:x}",
                out.bits(),
                expected_out.bits()
            ));
        }
        if detail != expected_detail {
            failures.push(format!("detail {detail:?}, expected {expected_detail:?}"));
        }
        if let Some(name) = row
            .error
            .strip_prefix("InvalidInput:")
            .or_else(|| row.error.strip_prefix("check:"))
        {
            let position = names.iter().position(|&n| n == name).unwrap();
            let positional_code = 1 + 256 * (i32::try_from(position).unwrap() + 1);
            if status != positional_code {
                failures.push(format!(
                    "InvalidInput:{name}: code {status}, expected {positional_code}"
                ));
            }
        }
        if result.is_err() {
            let mut retry = marker;
            let retry_code = call(&raw mut retry, ptr::null_mut());
            if retry_code != expected_code || retry.bits() != marker.bits() {
                failures.push(format!(
                    "null detail: code {retry_code}, output bits {:x}",
                    retry.bits()
                ));
            }
        }
        (result.is_err(), failures)
    }

    macro_rules! table {
    (@c taps, $v:expr) => { code($v.to_f64()) };
    (@c meter, $v:expr) => { code($v.to_f64()) };
    (@c $name:ident, $v:expr) => { *$v };
    (@core taps, $v:expr) => { ffi::taps_of(code($v.to_f64()))? };
    (@core meter, $v:expr) => { ffi::meter_of(code($v.to_f64()))? };
    (@core $name:ident, $v:expr) => { *$v };
    (@result value, $v:expr) => { Ok($v) };
    (@result fallible, $v:expr) => { $v };
    (@dispatch $dispatch:ident, $t:ty, $( $mode:ident $module:ident::$name:ident,
        $c:ident, ($($arg:ident),*); )*) => {
        fn $dispatch(row: &Row<'_>) -> (bool, Vec<String>) {
            let values: Vec<$t> = row.args.iter().map(|&v| <$t>::from_f64(v)).collect();
            match row.function {
                $(stringify!($name) => {
                    let [$($arg),*] = values.as_slice() else { panic!("wrong arity: {row:?}") };
                    let core_call = || -> Result<$t, Error> {
                        table!(@result $mode, core_crate::$module::$name::<$t>(
                            $(table!(@core $arg, $arg)),*
                        ))
                    };
                    let result = core_call();
                    compare(row, &[$(stringify!($arg)),*], result, |out, detail| {
                        // SAFETY: both pointers are separate writable values, or detail is null.
                        unsafe { ffi::$c($(table!(@c $arg, $arg),)* out, detail) }
                    })
                },)*
                name => panic!("unknown fixture function {name}"),
            }
        }
    };
    ($( $mode:ident $module:ident::$name:ident, $c64:ident, $c32:ident, ($($arg:ident),*); )*) => {
        const FUNCTIONS: &[&str] = &[$(stringify!($name)),*];
        const ARGUMENTS: &[(&str, &[&str])] = &[
            $((stringify!($name), &[$(stringify!($arg)),*])),*
        ];
        table!(@dispatch replay_f64, f64, $($mode $module::$name, $c64, ($($arg),*);)*);
        table!(@dispatch replay_f32, f32, $($mode $module::$name, $c32, ($($arg),*);)*);
    };
}

    #[rustfmt::skip]
table! {
    fallible valve::cv_to_kv, rm_fluidfittings_cv_to_kv, rm_fluidfittings_cv_to_kv_f32, (cv);
    fallible valve::kv_to_cv, rm_fluidfittings_kv_to_cv, rm_fluidfittings_kv_to_cv_f32, (kv);
    fallible valve::k_to_kv, rm_fluidfittings_k_to_kv, rm_fluidfittings_k_to_kv_f32, (k, d);
    fallible valve::kv_to_k, rm_fluidfittings_kv_to_k, rm_fluidfittings_kv_to_k_f32, (kv, d);
    fallible valve::k_to_cv, rm_fluidfittings_k_to_cv, rm_fluidfittings_k_to_cv_f32, (k, d);
    fallible valve::cv_to_k, rm_fluidfittings_cv_to_k, rm_fluidfittings_cv_to_k_f32, (cv, d);
    fallible basis::change_k_basis, rm_fluidfittings_change_k_basis, rm_fluidfittings_change_k_basis_f32, (k1, d1, d2);
    fallible basis::pressure_drop, rm_fluidfittings_pressure_drop, rm_fluidfittings_pressure_drop_f32, (k, rho, v);
    fallible basis::k_from_pressure_drop, rm_fluidfittings_k_from_pressure_drop, rm_fluidfittings_k_from_pressure_drop_f32, (dp, rho, v);
    fallible expansion::expansion_sudden, rm_fluidfittings_expansion_sudden, rm_fluidfittings_expansion_sudden_f32, (d1, d2);
    value entrance::entrance_sharp, rm_fluidfittings_entrance_sharp, rm_fluidfittings_entrance_sharp_f32, ();
    value entrance::exit_normal, rm_fluidfittings_exit_normal, rm_fluidfittings_exit_normal_f32, ();
    fallible entrance::entrance_rounded, rm_fluidfittings_entrance_rounded, rm_fluidfittings_entrance_rounded_f32, (d, rc);
    fallible entrance::entrance_angled, rm_fluidfittings_entrance_angled, rm_fluidfittings_entrance_angled_f32, (angle);
    fallible entrance::entrance_beveled, rm_fluidfittings_entrance_beveled, rm_fluidfittings_entrance_beveled_f32, (d, l, angle);
    fallible entrance::entrance_distance, rm_fluidfittings_entrance_distance, rm_fluidfittings_entrance_distance_f32, (d, t);
    fallible contraction::contraction_sudden, rm_fluidfittings_contraction_sudden, rm_fluidfittings_contraction_sudden_f32, (d1, d2);
    fallible contraction::contraction_rounded, rm_fluidfittings_contraction_rounded, rm_fluidfittings_contraction_rounded_f32, (d1, d2, rc);
    fallible contraction::contraction_conical, rm_fluidfittings_contraction_conical, rm_fluidfittings_contraction_conical_f32, (d1, d2, angle, fd);
    fallible diffuser::diffuser_conical, rm_fluidfittings_diffuser_conical, rm_fluidfittings_diffuser_conical_f32, (d1, d2, angle, fd);
    fallible bend::bend_rounded, rm_fluidfittings_bend_rounded, rm_fluidfittings_bend_rounded_f32, (d, rc, angle, fd);
    fallible bend::bend_miter, rm_fluidfittings_bend_miter, rm_fluidfittings_bend_miter_f32, (angle);
    fallible orifice::orifice_coefficient, rm_fluidfittings_orifice_coefficient, rm_fluidfittings_orifice_coefficient_f32, (d, d_o, re_d, taps);
    fallible orifice::orifice_expansibility, rm_fluidfittings_orifice_expansibility, rm_fluidfittings_orifice_expansibility_f32, (d, d_o, p1, p2, kappa);
    fallible orifice::orifice_pressure_loss, rm_fluidfittings_orifice_pressure_loss, rm_fluidfittings_orifice_pressure_loss_f32, (d, d_o, c, dp);
    fallible orifice::orifice_loss_coefficient, rm_fluidfittings_orifice_loss_coefficient, rm_fluidfittings_orifice_loss_coefficient_f32, (d, d_o, c);
    fallible nozzle::isa_1932_nozzle_coefficient, rm_fluidfittings_isa_1932_nozzle_coefficient, rm_fluidfittings_isa_1932_nozzle_coefficient_f32, (d, d_o, re_d);
    fallible nozzle::long_radius_nozzle_coefficient, rm_fluidfittings_long_radius_nozzle_coefficient, rm_fluidfittings_long_radius_nozzle_coefficient_f32, (d, d_o, re_d);
    fallible nozzle::venturi_nozzle_coefficient, rm_fluidfittings_venturi_nozzle_coefficient, rm_fluidfittings_venturi_nozzle_coefficient_f32, (d, d_o);
    fallible nozzle::nozzle_expansibility, rm_fluidfittings_nozzle_expansibility, rm_fluidfittings_nozzle_expansibility_f32, (d, d_o, p1, p2, kappa);
    fallible flow::mass_flow, rm_fluidfittings_mass_flow, rm_fluidfittings_mass_flow_f32, (meter, d, d_o, dp, rho, mu, epsilon);
    fallible flow::differential_pressure, rm_fluidfittings_differential_pressure, rm_fluidfittings_differential_pressure_f32, (meter, d, d_o, qm, rho, mu, epsilon);
}

    fn check_mappings() {
        let taps = [Taps::Corner, Taps::Flange, Taps::DAndHalfD];
        for (index, expected) in taps.into_iter().enumerate() {
            let code = i32::try_from(index).unwrap();
            assert_eq!(ffi::taps_of(code), Ok(expected));
            assert_eq!(ffi::meter_of(code), Ok(Meter::Orifice(expected)));
        }
        for (code, expected) in [
            (3, Meter::Isa1932Nozzle),
            (4, Meter::LongRadiusNozzle),
            (5, Meter::VenturiNozzle),
        ] {
            assert_eq!(ffi::meter_of(code), Ok(expected));
        }
    }

    type Replay = fn(&Row<'_>) -> (bool, Vec<String>);

    #[test]
    fn input_checks_through_c_exports() {
        let started = Instant::now();
        let files: [(&str, Replay); 2] = [
            (include_str!("../../tests/fixtures/values.tsv"), replay_f64),
            (
                include_str!("../../tests/fixtures/values_f32.tsv"),
                replay_f32,
            ),
        ];
        let mut total = 0;
        for (text, replay) in files {
            let mut count = 0;
            for (function, names) in active_arguments() {
                let checks: Vec<_> = names.iter().map(|name| format!("check:{name}")).collect();
                let mut row = rows(text)
                    .find(|r| r.function == function && r.error == "-")
                    .unwrap();
                assert_eq!(row.args.len(), names.len());
                for (j, &name) in names.iter().enumerate() {
                    let original = row.args[j];
                    let bad_values = match name {
                        "taps" => [-1.0, 3.0, 99.0],
                        "meter" => [-1.0, 6.0, 99.0],
                        _ => [f64::NAN, f64::INFINITY, f64::NEG_INFINITY],
                    };
                    for value in bad_values {
                        row.args[j] = value;
                        row.error = &checks[j];
                        let (is_error, failures) = replay(&row);
                        assert!(is_error && failures.is_empty(), "{row:?}: {failures:?}");
                        count += 1;
                    }
                    row.args[j] = original;
                    row.error = "-";
                }
                row.error = "null-out";
                assert_eq!(replay(&row).1, Vec::<String>::new());
                count += 1;
            }
            println!("input checks: {count} cases");
            let expected: usize = active_arguments()
                .iter()
                .map(|(_, names)| 3 * names.len() + 1)
                .sum();
            assert_eq!(count, expected, "input cases per type");
            total += count;
        }
        assert_eq!(
            total,
            2 * active_arguments()
                .iter()
                .map(|(_, n)| 3 * n.len() + 1)
                .sum::<usize>()
        );
        println!(
            "input checks: {total} cases in {:.6} s",
            started.elapsed().as_secs_f64()
        );
    }

    #[test]
    fn replay_values_through_c_exports() {
        check_mappings();
        assert_eq!(FUNCTIONS.len(), 32, "every C function stays bound");
        let started = Instant::now();
        let mut failures = Vec::new();
        let files: [(&str, &str, Replay); 2] = [
            (
                "values.tsv",
                include_str!("../../tests/fixtures/values.tsv"),
                replay_f64,
            ),
            (
                "values_f32.tsv",
                include_str!("../../tests/fixtures/values_f32.tsv"),
                replay_f32,
            ),
        ];
        let withdrawn = withdrawn_names();
        for (file, text, replay) in files {
            let mut counts = BTreeMap::new();
            let mut errors = 0;
            for row in rows(text) {
                *counts.entry(row.function).or_insert(0_usize) += 1;
                let (is_error, differences) = replay(&row);
                errors += usize::from(is_error);
                if !differences.is_empty() {
                    failures.push(format!(
                        "{file} {}{:?}: {}",
                        row.function,
                        row.args,
                        differences.join("; ")
                    ));
                }
            }
            let total: usize = counts.values().sum();
            println!("{file}: {total} rows, {errors} errors; rows per function: {counts:?}");
            let all_rows = text.lines().filter(|line| !line.starts_with('#')).count() - 1;
            let skipped = all_rows - total;
            assert!(skipped <= all_rows, "{file}: skipped rows");
            let listed = text
                .lines()
                .filter(|line| !line.starts_with('#'))
                .filter(|line| {
                    line.split('\t')
                        .next()
                        .is_some_and(|f| withdrawn.contains(&f))
                })
                .count();
            assert!(
                skipped >= listed,
                "{file}: whole-withdrawn rows are skipped"
            );
            let expected_errors = rows(text).filter(|r| r.error != "-").count();
            assert_eq!(errors, expected_errors, "{file}: core error count");
            for name in FUNCTIONS.iter().filter(|n| !withdrawn.contains(n)) {
                assert!(
                    counts.get(*name).is_some_and(|&count| count > 0),
                    "{file}: missing {name}"
                );
            }
        }
        println!(
            "replay elapsed: {:.6} seconds",
            started.elapsed().as_secs_f64()
        );
        assert!(
            failures.is_empty(),
            "{} differing rows (first 20):\n{}",
            failures.len(),
            failures
                .iter()
                .take(20)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
}
