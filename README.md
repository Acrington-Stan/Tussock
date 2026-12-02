<p align="center">
  <img src="assets/rusty_tussock_img.jpg" alt="Project Logo" width="200" />
</p>

## Tussock

[![License](https://img.shields.io/badge/License-Apache_2.0_%2B_Commons_Clause-brightgreen.svg)](./LICENSE.txt)
![Version](https://img.shields.io/badge/version-0.0.1-informational)
![Python](https://img.shields.io/badge/python-%3E%3D3.13-yellow)
![Rust](https://img.shields.io/badge/rust-%3E%3D1.95-orange)

&nbsp; Tussock (shorthand for Rusty Tussock Moth) is a Rust-based
Python library for mass spectrometry imaging (MSI) tools. Many 
operations involving MSI data require handling enormous amounts of 
information. While Python can do this well by itself, it can sometimes 
be slow on larger datasets, especially time-of-flight (ToF) data.

### Unit-binning 
***
&nbsp; One of the most fundamental ways to reduce data volume is to unit-bin 
the MSI hypercube. This essentially means the data points are rounded to the nearest whole
integer. There are two helper options to load and create unit-binned cubes, either the standard way 
via `h5py` or lazily via `dask`. Both loading methods use the same core binning function found
in `tussock.core` - which can be used itself if a helper is not needed.
```python
# Load data via dask
from tussock.dask_cube import dask_cube
# Load data via h5py 
from tussock.cube import unit_cube
```