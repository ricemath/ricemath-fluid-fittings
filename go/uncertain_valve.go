package fluidfittings

import "math"

// CvToKvU is CvToKv with an uncertainty for the input.
func CvToKvU[T Float](cv Measured[T]) (Uncertain[T], error) {
	v, s := split(cv)
	return CvToKvPropagate(v, s, nil)
}

// CvToKvPropagate is CvToKv with the full gradient [dcv].
func CvToKvPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return run(values, stdDevs, corr, []Limit{Above("cv", 0)},
		func(v []T) (T, error) { return CvToKv(v[0]) },
		func(_ []float64) []float64 { return []float64{kvPerCv[float64]()} })
}

// KvToCvU is KvToCv with an uncertainty for the input.
func KvToCvU[T Float](kv Measured[T]) (Uncertain[T], error) {
	v, s := split(kv)
	return KvToCvPropagate(v, s, nil)
}

// KvToCvPropagate is KvToCv with the full gradient [dkv].
func KvToCvPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return run(values, stdDevs, corr, []Limit{Above("kv", 0)},
		func(v []T) (T, error) { return KvToCv(v[0]) },
		func(_ []float64) []float64 { return []float64{1.0 / kvPerCv[float64]()} })
}

// KToKvU is KToKv with an uncertainty for each input.
func KToKvU[T Float](k, d Measured[T]) (Uncertain[T], error) {
	v, s := split(k, d)
	return KToKvPropagate(v, s, nil)
}

// KToKvPropagate is KToKv with the full gradient [dk, dd].
func KToKvPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return run(values, stdDevs, corr, []Limit{Above("k", 0), Above("d", 0)},
		func(v []T) (T, error) { return KToKv(v[0], v[1]) },
		func(x []float64) []float64 {
			k, d := x[0], x[1]
			kv := kvArea[float64]() * d * d * math.Sqrt(200.0/k)
			return []float64{-kv / (2.0 * k), 2.0 * kv / d}
		})
}

// KvToKU is KvToK with an uncertainty for each input.
func KvToKU[T Float](kv, d Measured[T]) (Uncertain[T], error) {
	v, s := split(kv, d)
	return KvToKPropagate(v, s, nil)
}

// KvToKPropagate is KvToK with the full gradient [dkv, dd].
func KvToKPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return run(values, stdDevs, corr, []Limit{Above("kv", 0), Above("d", 0)},
		func(v []T) (T, error) { return KvToK(v[0], v[1]) },
		func(x []float64) []float64 {
			kv, d := x[0], x[1]
			q := kvArea[float64]() * d * d / kv
			k := 200.0 * q * q
			return []float64{-2.0 * k / kv, 4.0 * k / d}
		})
}

// KToCvU is KToCv with an uncertainty for each input.
func KToCvU[T Float](k, d Measured[T]) (Uncertain[T], error) {
	v, s := split(k, d)
	return KToCvPropagate(v, s, nil)
}

// KToCvPropagate is KToCv with the full gradient [dk, dd].
func KToCvPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return run(values, stdDevs, corr, []Limit{Above("k", 0), Above("d", 0)},
		func(v []T) (T, error) { return KToCv(v[0], v[1]) },
		func(x []float64) []float64 {
			k, d := x[0], x[1]
			c := kvPerCv[float64]()
			kv := kvArea[float64]() * d * d * math.Sqrt(200.0/k)
			return []float64{-kv / (2.0 * k) / c, 2.0 * kv / d / c}
		})
}

// CvToKU is CvToK with an uncertainty for each input.
func CvToKU[T Float](cv, d Measured[T]) (Uncertain[T], error) {
	v, s := split(cv, d)
	return CvToKPropagate(v, s, nil)
}

// CvToKPropagate is CvToK with the full gradient [dcv, dd].
func CvToKPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return run(values, stdDevs, corr, []Limit{Above("cv", 0), Above("d", 0)},
		func(v []T) (T, error) { return CvToK(v[0], v[1]) },
		func(x []float64) []float64 {
			cv, d := x[0], x[1]
			q := kvArea[float64]() * d * d / (cv * kvPerCv[float64]())
			k := 200.0 * q * q
			return []float64{-2.0 * k / cv, 4.0 * k / d}
		})
}
