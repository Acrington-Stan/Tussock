use numpy::{IntoPyArray, PyArray1, PyArray2, PyArrayMethods};
use pyo3::prelude::*;

#[pyfunction]
fn unit_bin<'py>(
    py: Python<'py>,
    mz: &Bound<'py, PyArray1<f64>>,
    intensity: &Bound<'py, PyArray1<f64>>,
    bin_width: f64,
    min_mz: f64,
    n_bins: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    let mz = mz.readonly();
    let intensity = intensity.readonly();
    let mz = mz.as_slice()?;
    let intensity = intensity.as_slice()?;
    let out = py.detach(move || {
        let mut out = vec![0.0f64; n_bins];
        for (&m, &i) in mz.iter().zip(intensity.iter()) {
            let idx = ((m - min_mz) / bin_width) as isize;
            if idx >= 0 && (idx as usize) < n_bins {
                out[idx as usize] += i;
            }
        }
        out
    });
    Ok(out.into_pyarray(py))
}

#[pyfunction]
fn unit_bin_rows<'py>(
    py: Python<'py>,
    mz: &Bound<'py, PyArray1<f64>>,
    intensities: &Bound<'py, PyArray2<f64>>,
    bin_width: f64,
    min_mz: f64,
    n_bins: usize,
) -> PyResult<Bound<'py, PyArray2<f64>>> {
    let mz_ro = mz.readonly();
    let int_ro = intensities.readonly();
    let mz = mz_ro.as_slice()?;
    let ints = int_ro.as_slice()?;

    let n_points = mz.len();
    if n_points == 0 || ints.len() % n_points != 0 {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "intensities row length must equal the mz length",
        ));
    }
    let n_y = ints.len() / n_points;

    let idx: Vec<i64> = mz
        .iter()
        .map(|&m| ((m - min_mz) / bin_width) as i64)
        .collect();

    let out = py.detach(move || {
        let mut out = vec![0.0f64; n_y * n_bins];
        for y in 0..n_y {
            let spec = &ints[y * n_points..(y + 1) * n_points];
            let base = y * n_bins;
            for (j, &i) in spec.iter().enumerate() {
                let k = idx[j];
                if k >= 0 && (k as usize) < n_bins {
                    out[base + k as usize] += i;
                }
            }
        }
        out
    });
    let flat = out.into_pyarray(py);
    Ok(flat.reshape([n_y, n_bins])?)
}

#[pymodule]
fn core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(unit_bin, m)?)?;
    m.add_function(wrap_pyfunction!(unit_bin_rows, m)?)?;
    Ok(())
}