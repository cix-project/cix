# Archived integration qualification evidence

This file separates prior integration observations from current product
documentation. It is evidence for source investigation only. It does not
qualify a current source revision, artifact, host, platform or release.

## Python host integration

Prior Python, Numcodecs and Zarr checks referenced CIX-250 and CIX-257,
multiple interpreter and NumPy tuples, a historical c950 native component and
specific runner and pull-request results. Those records remain outside the
current binding contract because they do not establish current host support.
The binding retains explicit registration, trusted-library and failure-boundary
requirements. Reproduce selected tests against the exact current source and
record the result through the approved qualification path.

## Host adapters

Prior focused checks were recorded for Blosc2 3.3.2, Hadoop Common 3.4.1,
RocksDB 10.10.1, 7-Zip SDK 26.03, the portable WebAssembly subset and
WiredTiger 11.3.1. They remain source-bound receipts. Each current adapter
guide identifies its pinned upstream contract and the qualification that a
selected distribution must perform.

## Squash provisioning

The former Squash guide described an observed upstream branch and release-page
state. The active guide now specifies only the exact required source revision
and recursive-source requirements. Verify availability, source identity and
licensing at provisioning time.
