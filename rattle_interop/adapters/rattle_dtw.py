"""Linear-memory dynamic time warping distance for unsigned integer series."""
import subprocess
from pathlib import Path


def _execute(payload):
    binary = Path(__file__).with_name('_rattle_dtw_data') / 'worker'
    if not binary.is_file():
        raise RuntimeError('Build and install the package before using the worker')
    reply = subprocess.run([str(binary)], input=payload, capture_output=True, timeout=60)
    if reply.returncode == 2:
        raise ValueError('Input violates the worker contract')
    if reply.returncode:
        raise RuntimeError(f'Worker failed with exit status {reply.returncode}')
    return reply.stdout

import struct


def distance(x, y):
    '''Global, unwindowed dynamic time warping with scalar absolute costs.'''
    for seq in (x, y):
        if not isinstance(seq, (list, tuple)) or not 1 <= len(seq) <= 4096:
            raise ValueError('Expected 1 to 4096 samples per series')
        if any(type(v) is not int or not 0 <= v <= 0xffffffff for v in seq):
            raise ValueError('Expected unsigned 32-bit integer samples')
    payload = struct.pack(f'<{len(x)+len(y)+2}I', len(x), len(y), *x, *y)
    return struct.unpack('<Q', _execute(payload))[0]
