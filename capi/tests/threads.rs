//! Concurrent fixture replay through caller-owned C outputs and error details.
#[cfg(test)]
mod tests {
    use ricemath_fluid_fittings::Float;
    use ricemath_fluid_fittings_capi::{self as ffi, RmFluidfittingsErrorDetail as Detail};

    const FUNCTIONS: [&str; 4] = [
        "mass_flow",
        "orifice_coefficient",
        "k_to_cv",
        "diffuser_conical",
    ];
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

    #[derive(Debug)]
    struct Row<'a> {
        function: &'a str,
        args: Vec<f64>,
    }

    fn rows(text: &str) -> Vec<Row<'_>> {
        let mut lines = text.lines().filter(|line| !line.starts_with('#'));
        assert_eq!(
            lines.next(),
            Some("function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\tscale\tk\tx\tmono\tgroup")
        );
        lines
            .filter_map(|line| {
                let fields: Vec<_> = line.split('\t').collect();
                assert_eq!(fields.len(), 15, "bad fixture row: {line}");
                FUNCTIONS.contains(&fields[0]).then(|| Row {
                    function: fields[0],
                    args: fields[1..8]
                        .iter()
                        .filter(|&&v| v != "-")
                        .map(|v| v.parse().unwrap())
                        .collect(),
                })
            })
            .collect()
    }

    fn code(value: f64) -> i32 {
        assert_eq!(value.fract().to_bits(), 0.0_f64.to_bits());
        value.to_string().parse().unwrap()
    }

    type Outcome = (i32, u64, Detail);
    type Replay = fn(&Row<'_>) -> Outcome;

    macro_rules! dispatch {
        (@bits f64, $value:expr) => { $value.to_bits() };
        (@bits f32, $value:expr) => { u64::from($value.to_bits()) };
        (@arg meter, $value:expr) => { code($value.to_f64()) };
        (@arg taps, $value:expr) => { code($value.to_f64()) };
        (@arg $name:ident, $value:expr) => { *$value };
        ($dispatch:ident, $t:ident, $($name:ident, $c:ident, ($($arg:ident),*);)*) => {
            fn $dispatch(row: &Row<'_>) -> Outcome {
                let values: Vec<$t> = row.args.iter().map(|&v| <$t>::from_f64(v)).collect();
                let mut out: $t = -12345.0;
                let mut detail = JUNK;
                let status = match row.function {
                    $(stringify!($name) => {
                        let [$($arg),*] = values.as_slice() else { panic!("wrong arity: {row:?}") };
                        // SAFETY: out and detail are separate, aligned, writable local values.
                        unsafe { ffi::$c($(dispatch!(@arg $arg, $arg),)* &raw mut out, &raw mut detail) }
                    },)*
                    name => panic!("unknown fixture function {name}"),
                };
                (status, dispatch!(@bits $t, out), detail)
            }
        };
    }

    #[rustfmt::skip]
    dispatch! { replay_f64, f64,
        mass_flow, rm_fluidfittings_mass_flow, (meter, d, d_o, dp, rho, mu, epsilon);
        orifice_coefficient, rm_fluidfittings_orifice_coefficient, (d, d_o, re_d, taps);
        k_to_cv, rm_fluidfittings_k_to_cv, (k, d);
        diffuser_conical, rm_fluidfittings_diffuser_conical, (d1, d2, angle, fd);
    }
    #[rustfmt::skip]
    dispatch! { replay_f32, f32,
        mass_flow, rm_fluidfittings_mass_flow_f32, (meter, d, d_o, dp, rho, mu, epsilon);
        orifice_coefficient, rm_fluidfittings_orifice_coefficient_f32, (d, d_o, re_d, taps);
        k_to_cv, rm_fluidfittings_k_to_cv_f32, (k, d);
        diffuser_conical, rm_fluidfittings_diffuser_conical_f32, (d1, d2, angle, fd);
    }

    #[test]
    fn concurrent_calls_match_serial_codes_bits_and_details() {
        let files: [(&str, Replay); 2] = [
            (include_str!("../../tests/fixtures/values.tsv"), replay_f64),
            (
                include_str!("../../tests/fixtures/values_f32.tsv"),
                replay_f32,
            ),
        ];
        for (text, replay) in files {
            let rows = rows(text);
            let baseline: Vec<_> = rows.iter().map(replay).collect();
            for function in FUNCTIONS {
                assert!(
                    rows.iter()
                        .zip(&baseline)
                        .any(|(row, result)| row.function == function && result.0 == 0)
                );
                assert!(
                    rows.iter()
                        .zip(&baseline)
                        .any(|(row, result)| row.function == function && result.0 != 0)
                );
            }
            std::thread::scope(|scope| {
                for thread in 0..4 {
                    let rows = &rows;
                    let baseline = &baseline;
                    scope.spawn(move || {
                        for round in 0..3 {
                            for offset in 0..rows.len() {
                                let index = (thread * rows.len() / 4 + offset) % rows.len();
                                assert_eq!(
                                    replay(&rows[index]),
                                    baseline[index],
                                    "thread {thread}, round {round}, row {index}: {:?}",
                                    rows[index]
                                );
                            }
                        }
                    });
                }
            });
            println!("threads: {} rows, 4 threads, 3 rounds", rows.len());
        }
    }
}
