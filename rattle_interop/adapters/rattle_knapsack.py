"""Exact zero-one knapsack with deterministic reconstruction of the selected items."""
import subprocess
from pathlib import Path


def _execute(payload):
    binary = Path(__file__).with_name('_rattle_knapsack_data') / 'worker'
    if not binary.is_file():
        raise RuntimeError('Build and install the package before using the worker')
    reply = subprocess.run([str(binary)], input=payload, capture_output=True, timeout=60)
    if reply.returncode == 2:
        raise ValueError('Input violates the worker contract')
    if reply.returncode:
        raise RuntimeError(f'Worker failed with exit status {reply.returncode}')
    return reply.stdout

import struct


def solve(sizes, values, capacity):
    '''Return (maximum value, increasing list of selected item indices).'''
    if not all(type(seq) in (list, tuple) for seq in (sizes, values)):
        raise TypeError('Expected lists or tuples')
    n = len(sizes)
    if (type(capacity) is not int or not 0 <= capacity <= 1_000_000 or
            n != len(values) or n > 4096 or n * (capacity + 1) > 32_000_000):
        raise ValueError('Inconsistent shape, invalid capacity or oversized problem')
    for seq, lower in ((sizes, 1), (values, 0)):
        if any(type(x) is not int or not lower <= x <= 0xffffffff for x in seq):
            raise ValueError('Invalid size or value')
    result = _execute(struct.pack(f'<{2*n+1}I', capacity, *sizes, *values))
    return struct.unpack_from('<Q', result)[0], [i for i, in struct.iter_unpack('<I', result[8:])]
