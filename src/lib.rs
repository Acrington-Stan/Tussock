use numpy::{IntoPyArray, PyArray1, PyArrayMethods};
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

#[pymodule]
fn tussock(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(unit_bin, m)?)?;
    Ok(())
}