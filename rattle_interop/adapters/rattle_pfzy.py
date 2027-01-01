"""Batch fuzzy matching with scores and highlight positions for ASCII labels."""
import subprocess
from pathlib import Path


def _execute(payload):
    binary = Path(__file__).with_name('_rattle_pfzy_data') / 'worker'
    if not binary.is_file():
        raise RuntimeError('Build and install the package before using the worker')
    reply = subprocess.run([str(binary)], input=payload, capture_output=True, timeout=60)
    if reply.returncode == 2:
        raise ValueError('Input violates the worker contract')
    if reply.returncode:
        raise RuntimeError(f'Worker failed with exit status {reply.returncode}')
    return reply.stdout

import struct
from math import inf


def rank_many(query, choices):
    '''Compute an ordered fuzzy score and matching indices per ASCII candidate.'''
    if (type(query) is not str or not 1 <= len(query) <= 32 or not query.isascii()
            or not query.isalpha() or not query.islower()):
        raise ValueError('Use a query of 1 to 32 lowercase ASCII letters')
    if type(choices) not in (list, tuple) or len(choices) > 50000:
        raise ValueError('Supply up to 50,000 labels')
    if not choices:
        return []
    packet = bytearray([len(query)])
    packet.extend(query.encode('ascii'))
    for text in choices:
        if type(text) is not str or len(text) > 255 or not text.isascii():
            raise ValueError('Each candidate must contain up to 255 ASCII characters')
        packet.append(len(text))
        packet.extend(text.encode('ascii'))
        if len(packet) > 4096000:
            raise ValueError('Request exceeds 4,096,000 bytes')
    reply = _execute(packet)
    pos = 0
    rows = []
    for _ in choices:
        value, = struct.unpack_from('<d', reply, pos)
        pos += 8
        indices = None
        if value != -inf:
            indices = list(reply[pos:pos+len(query)])
            pos += len(query)
        rows.append((value, indices))
    if pos != len(reply):
        raise RuntimeError('Bad score table')
    return rows
