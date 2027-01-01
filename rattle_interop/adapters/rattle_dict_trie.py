"""Batched dictionary lookup within a bounded Levenshtein distance."""
import subprocess
from pathlib import Path


def _execute(payload):
    binary = Path(__file__).with_name('_rattle_dict_trie_data') / 'worker'
    if not binary.is_file():
        raise RuntimeError('Build and install the package before using the worker')
    reply = subprocess.run([str(binary)], input=payload, capture_output=True, timeout=60)
    if reply.returncode == 2:
        raise ValueError('Input violates the worker contract')
    if reply.returncode:
        raise RuntimeError(f'Worker failed with exit status {reply.returncode}')
    return reply.stdout

from array import array
import struct
import sys


def lookup_many(words, queries, limit=1):
    '''Return sorted unique lowercase words within edit distance limit for each query.'''
    if type(limit) is not int or not 0 <= limit <= 2:
        raise ValueError('Use edit distance 0, 1 or 2')
    if type(words) not in (tuple, list) or type(queries) not in (tuple, list):
        raise TypeError('Expected sequences of strings')
    if len(words)>20000 or len(queries)>2000 or len(words)*len(queries)>2000000:
        raise ValueError('Oversized vocabulary or query batch')
    if any(type(s) is not str or not 1 <= len(s) <= 32 or not s.isascii() or
           not s.isalpha() or not s.islower() for seq in (words, queries) for s in seq):
        raise ValueError('Use words of 1 to 32 lowercase ASCII letters')
    if not words or not queries:
        return [[] for _ in queries]
    request = struct.pack('<BI', limit, len(words)) + '\0'.join([*words,*queries]).encode('ascii')
    if len(request) > 600000:
        raise ValueError('Request is too large')
    encoded = array('I', _execute(request))
    if sys.byteorder != 'little' or encoded.itemsize != 4:
        raise RuntimeError('Requires little-endian 32-bit unsigned integers')
    results = []
    i = 0
    for _ in queries:
        end = i+1+encoded[i]
        results.append([words[j] for j in encoded[i+1:end]])
        i = end
    if i != len(encoded):
        raise RuntimeError('Unexpected response length')
    return results
