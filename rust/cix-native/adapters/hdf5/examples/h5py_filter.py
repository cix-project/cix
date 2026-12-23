"""Optional h5py integration for the experimental CIX HDF5 filter.

Build H5Zcix with the deployment's chosen CIX_HDF5_FILTER_ID, put that shared
library in HDF5_PLUGIN_PATH before Python starts, then provide the same ID here.
"""
import argparse
import hashlib
import os
from pathlib import Path
import subprocess
import sys

import h5py
import numpy as np

# [parameter ABI, profile, workers, output MiB, memory MiB]
FILTER_PARAMETERS = (1, 2, 1, 8, 64)


def require(condition, message):
    # Unlike assert, these regression checks remain active under python -O.
    if not condition:
        raise RuntimeError(message)


def confirmed_chunk(dataset, filter_id):
    require(dataset.shape == (1024,) and dataset.chunks == (1024,),
            "Expected the example's single allocated chunk")
    require(dataset.dtype.kind == "u" and dataset.dtype.itemsize == 4,
            "Expected uint32 values")
    dcpl = dataset.id.get_create_plist()
    require(dcpl.get_nfilters() == 1, "Expected only the CIX filter")
    stored_id, flags, parameters, _ = dcpl.get_filter(0)
    require(stored_id == filter_id and flags == h5py.h5z.FLAG_OPTIONAL
            and tuple(parameters) == FILTER_PARAMETERS,
            "Persisted CIX filter ID, flags or parameters differ")
    mask, encoded = dataset.id.read_direct_chunk((0,))
    require(mask == 0 and 0 < len(encoded) < 4096,
            "Chunk is absent, unfiltered or did not shrink")
    return hashlib.sha256(encoded).hexdigest()


def missing_plugin_reader(path, filter_id, digest, hdf5_version):
    require(os.environ.get("HDF5_PLUGIN_PRELOAD") == "::"
            and "HDF5_PLUGIN_PATH" not in os.environ,
            "Child must start with plugin discovery disabled")
    require(h5py.version.hdf5_version == hdf5_version,
            "Parent and child loaded different HDF5 versions")
    require(not h5py.h5z.filter_avail(filter_id),
            "CIX filter unexpectedly registered in fresh reader")
    # Opening the file, locating the dataset and reading metadata/raw bytes must
    # succeed. None of these failures counts as the expected missing decoder.
    with h5py.File(path, "r") as handle:
        dataset = handle["values"]
        require(confirmed_chunk(dataset, filter_id) == digest,
                "Raw filtered chunk changed after the positive readback")
        try:
            dataset[:]
        except OSError as error:
            message = str(error).lower()
            require("filter" in message and any(text in message for text in (
                "not registered", "not available", "unavailable",
            )), "Read failed without an explicit unavailable-filter diagnostic: "
                + str(error))
            require(not h5py.h5z.filter_avail(filter_id),
                    "Filter became available during the negative read")
            print("missing-plugin reader: expected unavailable-filter failure:", error)
        else:
            raise RuntimeError("Filtered read unexpectedly succeeded without CIX")


def check_existing(path, filter_id):
    require(h5py.h5z.filter_avail(filter_id),
            "Positive control requires the qualified CIX plugin")
    require(h5py.h5z.get_filter_info(filter_id)
            & h5py.h5z.FILTER_CONFIG_DECODE_ENABLED,
            "Positive control requires CIX decoding support")
    data = (np.arange(1024, dtype=np.uint32) % 11).copy()
    with h5py.File(path, "r") as handle:
        dataset = handle["values"]
        digest = confirmed_chunk(dataset, filter_id)
        require(np.array_equal(dataset[:], data),
                "Positive control failed exact decoded readback")
    # exec a new interpreter, not a fork-only worker: the parent's filter
    # registry and decoded chunk cache must not satisfy the negative read.
    env = os.environ.copy()
    env.pop("HDF5_PLUGIN_PATH", None)
    # Unsetting PATH alone permits HDF5's compiled-in default search path.
    env["HDF5_PLUGIN_PRELOAD"] = "::"
    subprocess.run(
        [sys.executable, "-I", str(Path(__file__).resolve()),
         "--missing-plugin-child", str(path), str(filter_id), digest,
         h5py.version.hdf5_version],
        env=env, check=True, timeout=60,
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check-existing", type=Path,
                        help="Read-only regression on an existing example file")
    parser.add_argument("--missing-plugin-child", nargs=4,
                        metavar=("FILE", "FILTER_ID", "CHUNK_SHA256", "HDF5_VERSION"),
                        help=argparse.SUPPRESS)
    args = parser.parse_args()
    require(not (args.check_existing and args.missing_plugin_child),
            "Choose one reader mode")
    if args.missing_plugin_child:
        path, filter_id, digest, version = args.missing_plugin_child
        missing_plugin_reader(path, int(filter_id), digest, version)
        return

    filter_id = int(os.environ["CIX_HDF5_FILTER_ID"])
    require(256 <= filter_id <= 65535, "Expected an explicit deployment filter ID")
    if args.check_existing:
        check_existing(args.check_existing.resolve(strict=True), filter_id)
        return

    # Original example writer; --check-existing never reaches this branch.
    require(h5py.h5z.filter_avail(filter_id),
            "CIX HDF5 plugin was not loaded; set HDF5_PLUGIN_PATH before starting Python")
    data = (np.arange(1024, dtype=np.uint32) % 11).copy()
    path = Path("cix-filter-example.h5").resolve()
    with h5py.File(path, "w") as handle:
        space = h5py.h5s.create_simple(data.shape)
        dcpl = h5py.h5p.create(h5py.h5p.DATASET_CREATE)
        dcpl.set_chunk(data.shape)
        dcpl.set_filter(filter_id, h5py.h5z.FLAG_OPTIONAL, FILTER_PARAMETERS)
        dataset = h5py.h5d.create(handle.id, b"values", h5py.h5t.NATIVE_UINT32, space, dcpl=dcpl)
        dataset.write(h5py.h5s.ALL, h5py.h5s.ALL, data)
        dataset.close()
    check_existing(path, filter_id)


if __name__ == "__main__":
    main()
