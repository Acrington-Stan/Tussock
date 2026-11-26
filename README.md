<p align="center">
  <img src="assets/rusty_tussock_img.jpg" alt="Project Logo" width="200" />
</p>

## Tussock

[![License](https://img.shields.io/badge/License-Apache_2.0_%2B_Commons_Clause-brightgreen.svg)](./LICENSE.txt)
![Version](https://img.shields.io/badge/version-0.0.1-informational)

&nbsp; Tussock (shorthand for Rusty Tussock Moth) is a Rust-based
Python library for mass spectrometry imaging (MSI) tools. Many 
operations involving MSI data require handling enormous amounts of 
information. While Python can do this well by itself, it can sometimes 
be slow on larger datasets, especially time-of-flight (ToF) data.

### Unit-binning 
***
&nbsp; One of the most fundamental ways to reduce data volume is to unit-bin 
the MSI hypercube. This essentially means the data is rounded to the nearest whole
integer. 