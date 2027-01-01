"""Largest-triangle downsampling for integer-valued time series in NumPy arrays."""
import subprocess
from pathlib import Path


def _execute(payload):
    binary = Path(__file__).with_name('_rattle_lttb_data') / 'worker'
    if not binary.is_file():
        raise RuntimeError('Build and install the package before using the worker')
    reply = subprocess.run([str(binary)], input=payload, capture_output=True, timeout=60)
    if reply.returncode == 2:
        raise ValueError('Input violates the worker contract')
    if reply.returncode:
        raise RuntimeError(f'Worker failed with exit status {reply.returncode}')
    return reply.stdout

import numpy as np
import struct


def downsample(data, n_out):
    '''Select n_out rows for a plot using largest-triangle-three-buckets.'''
    if (not isinstance(data, np.ndarray) or data.ndim != 2 or data.shape[1] != 2
            or data.dtype != np.dtype('<f8') or type(n_out) is not int
            or not 3 <= n_out <= len(data) <= 1_000_000):
        raise ValueError('Expected an n by 2 float64 array and a valid output size')
    packet = struct.pack('<I', n_out) + data.tobytes(order='C')
    indices = np.frombuffer(_execute(packet), dtype='<u4')
    if len(indices) != n_out:
        raise RuntimeError('Unexpected result length')
    return data[indices]
