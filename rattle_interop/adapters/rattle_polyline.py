"""Encode latitude and longitude tracks as Google-style polyline strings."""
import subprocess
from pathlib import Path


def _execute(payload):
    binary = Path(__file__).with_name('_rattle_polyline_data') / 'worker'
    if not binary.is_file():
        raise RuntimeError('Build and install the package before using the worker')
    reply = subprocess.run([str(binary)], input=payload, capture_output=True, timeout=60)
    if reply.returncode == 2:
        raise ValueError('Input violates the worker contract')
    if reply.returncode:
        raise RuntimeError(f'Worker failed with exit status {reply.returncode}')
    return reply.stdout

from array import array
from itertools import chain
import sys


def encode(coordinates, precision=5, geojson=False):
    '''Encode an ordered list of coordinates into a compact ASCII path.'''
    if type(precision) is not int or not 0 <= precision <= 7:
        raise ValueError('precision must be an integer in [0, 7]')
    if type(geojson) is not bool:
        raise ValueError('geojson must be a boolean')
    width = 2
    if type(coordinates) not in (list, tuple) or len(coordinates) > 250000:
        raise ValueError('Supply up to 250,000 points')
    if any(type(p) not in (tuple, list) or len(p) != width for p in coordinates):
        raise ValueError('Invalid point dimensions')
    values = array('d', chain.from_iterable(coordinates))
    if sys.byteorder != 'little' or values.itemsize != 8:
        raise RuntimeError('Requires little-endian doubles')
    return _execute(bytes([precision, int(geojson), 0, 0]) + values.tobytes()).decode('ascii')
