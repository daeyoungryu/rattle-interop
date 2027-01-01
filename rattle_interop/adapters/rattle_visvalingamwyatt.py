"""Visvalingam-Whyatt effective area thresholds for integer paths."""
import subprocess
from pathlib import Path


def _execute(payload):
    binary = Path(__file__).with_name('_rattle_visvalingamwyatt_data') / 'worker'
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


def thresholds(points):
    '''Compute a monotone effective area for every point of an open path.'''
    if type(points) not in (list, tuple) or not 3 <= len(points) <= 100000:
        raise ValueError('Expected 3 through 100,000 points')
    if any(type(pt) not in (list, tuple) or len(pt) != 2 for pt in points):
        raise ValueError('Each point must be a coordinate pair')
    flat = list(chain.from_iterable(points))
    if any(type(v) is not int or abs(v)>1_000_000 for v in flat):
        raise ValueError('Coordinates must be integers of magnitude up to 1,000,000')
    if sys.byteorder != 'little' or array('i').itemsize != 4 or array('d').itemsize != 8:
        raise RuntimeError('Unexpected array layout')
    out = array('d', _execute(array('i', flat).tobytes()))
    if len(out) != len(points):
        raise RuntimeError('Unexpected result length')
    return out.tolist()
