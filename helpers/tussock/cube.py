# --- Package Import --- #
import h5py, numpy as np, time
from tussock.core import unit_bin_rows, unit_bin

# --- Main --- #
def unit_cube(path, z=0, bin_width=1.0):
    """
    Bin all spectra within mass spec hyperspectral cube.

    :param path: str - path to NeXuS or HDF5 file.
    :param z: int - z-axis index, default 0.
    :param bin_width: float - desired bin width for cube, default 1.0.

    :return: numpy.ndarray - binned hyperspectral cube with shape (n_x, n_y, n_bins).
    """
    start = time.time()

    with h5py.File(path, 'r') as f:
        dset = f['entry/spectra/data/signal']
        mz = f['entry/spectra/data/mass'][()].astype(np.float64) # Read full array

        min_mz = float(np.floor(np.min(mz)))
        max_mz = float(np.ceil(np.max(mz)))

        n_bins = int(max_mz - min_mz) + 1

        _, n_x, n_y, _ = dset.shape
        cube = np.zeros((n_x, n_y, n_bins), dtype=np.float32)

        for x in range(n_x):
            row = dset[z, x, :, :].astype(np.float64)
            cube[x] = unit_bin_rows(mz, row, bin_width, min_mz, n_bins)
        #for x in range(n_x):
        #    row = dset[z, x, :, :].astype(np.float64)

            #for y in range(n_y):
            #    cube[x, y] = unit_bin(mz, row[y], bin_width, min_mz, n_bins)

    runtime = time.time() - start
    print(f"Cube build time: {runtime:.2f} seconds")

    return cube