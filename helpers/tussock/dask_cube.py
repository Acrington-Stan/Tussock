# --- Package Import --- #
import dask.array as da, numpy as np, h5py
from tussock.core import unit_bin_rows
import xarray
import zarr
import time

# --- Main --- #
def dask_cube(filepath, out_path, z=0, bin_width=1.0, x_chunk=8, y_chunk=32):
    """
    Construct a unit-binned mass spec hyperspectral cube using lazy loading via dask, minimising file I/O
    but requires a copy to be written to disk as a zarr file

    :param filepath: str - path to NeXuS or HDF5 file.
    :param out_path: str - path to output zarr location.
    :param z: int - z-axis index, default 0.
    :param bin_width: float - desired bin width for cube, default 1.0.
    :param x_chunk: int - number of x chunks, default 8.
    :param y_chunk: int - number of y chunks, default 32.

    :return: .zarr - outputs .zarr file to desired location, allowing lazy interaction with datacube
    """
    start = time.time()

    with h5py.File(filepath, 'r') as f:
        dset = f['entry/spectra/data/signal']
        mz = f['entry/spectra/data/mass'][()].astype(np.float64)

        min_mz = float(np.floor(mz.min()))
        max_mz = float(np.ceil(mz.max()))
        n_bins = int(max_mz - min_mz) + 1

        spec = da.from_array(dset,
                             chunks=(1, x_chunk, y_chunk, -1),
                             lock=True)[z]

        out = spec.map_blocks(
            _bin_block, mz, bin_width, min_mz, n_bins,
            dtype=np.float64,
            chunks=(spec.chunks[0], spec.chunks[1], (n_bins,)),)

        out.to_zarr(out_path, component='cube', mode='w')

        runtime = time.time() - start
        print(f"Dask cube build time: {runtime:.2f} seconds")

def _bin_block(block, mz, bin_width, min_mz, n_bins):
    nx, ny, _ = block.shape
    flat = np.ascontiguousarray(block.reshape(nx * ny, -1), dtype=np.float64)
    out = unit_bin_rows(mz, flat, bin_width, min_mz, n_bins)

    return out.reshape(nx, ny, n_bins)