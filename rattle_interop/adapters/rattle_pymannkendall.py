"""Batch Sen slopes and Conover intercepts for regularly sampled series."""
import subprocess
from pathlib import Path


def _execute(payload):
    binary = Path(__file__).with_name('_rattle_pymannkendall_data') / 'worker'
    if not binary.is_file():
        raise RuntimeError('Build and install the package before using the worker')
    reply = subprocess.run([str(binary)], input=payload, capture_output=True, timeout=60)
    if reply.returncode == 2:
        raise ValueError('Input violates the worker contract')
    if reply.returncode:
        raise RuntimeError(f'Worker failed with exit status {reply.returncode}')
    return reply.stdout

import struct
import numpy as np


def sens_slope_many(series):
    '''Return a two-column array of Sen slopes and Conover intercepts.'''
    if (type(series) is not np.ndarray or series.ndim != 2
            or series.dtype != np.dtype('<f8')):
        raise ValueError('Expected a two-dimensional float64 array')
    n, w = series.shape
    if not (n > 0 and 2 <= w <= 2048 and series.size <= 1048576 and
            n*w*(w-1)//2 <= 16000000):
        raise ValueError('Batch dimensions exceed limits')
    data = _execute(struct.pack('<I', w) + series.tobytes())
    return np.frombuffer(data, dtype='<f8').reshape(n, 2).copy()
