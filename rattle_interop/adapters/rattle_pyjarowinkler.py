"""Batched Unicode Jaro-Winkler similarity with Python rounding."""
import subprocess
from pathlib import Path


def _execute(payload):
    binary = Path(__file__).with_name('_rattle_pyjarowinkler_data') / 'worker'
    if not binary.is_file():
        raise RuntimeError('Build and install the package before using the worker')
    reply = subprocess.run([str(binary)], input=payload, capture_output=True, timeout=60)
    if reply.returncode == 2:
        raise ValueError('Input violates the worker contract')
    if reply.returncode:
        raise RuntimeError(f'Worker failed with exit status {reply.returncode}')
    return reply.stdout

import struct


def similarities(pairs, decimals=2):
    '''Batch Jaro-Winkler similarities with default prefix scaling.'''
    if type(decimals) is not int or not 0 <= decimals <= 15:
        raise ValueError('decimals must be an integer between 0 and 15')
    if type(pairs) not in (list, tuple) or len(pairs) > 100000:
        raise ValueError('Expected at most 100,000 string pairs')
    if not pairs:
        return []
    message = bytearray()
    for pair in pairs:
        if type(pair) not in (tuple, list) or len(pair) != 2:
            raise ValueError('Expected pairs of strings')
        for item in pair:
            if type(item) is not str or len(item) > 128:
                raise ValueError('Expected strings of at most 128 code points')
            encoded = item.strip().encode('utf-8')
            message.extend(len(encoded).to_bytes(2, 'little'))
            message.extend(encoded)
        if len(message) > 8388608:
            raise ValueError('Batch exceeds 8 MiB')
    data = _execute(message)
    if len(data) != len(pairs)*8:
        raise RuntimeError('Unexpected output length')
    return [round(x, decimals) for x, in struct.iter_unpack('<d', data)]
