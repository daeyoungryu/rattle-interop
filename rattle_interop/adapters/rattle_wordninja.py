"""Minimum-cost segmentation of joined ASCII words with a user-supplied vocabulary."""
import subprocess
from pathlib import Path


def _execute(payload):
    binary = Path(__file__).with_name('_rattle_wordninja_data') / 'worker'
    if not binary.is_file():
        raise RuntimeError('Build and install the package before using the worker')
    reply = subprocess.run([str(binary)], input=payload, capture_output=True, timeout=60)
    if reply.returncode == 2:
        raise ValueError('Input violates the worker contract')
    if reply.returncode:
        raise RuntimeError(f'Worker failed with exit status {reply.returncode}')
    return reply.stdout

import math
import struct


class Segmenter:
    '''A reusable model of costs for lowercase ASCII words.'''

    def __init__(self, costs):
        trie = {}
        count = 1
        for word, weight in costs.items():
            if (not isinstance(word, str) or not word.isascii() or not word.isalpha()
                    or word.lower() != word or len(word) > 128):
                raise ValueError('Supply 1 to 128 lowercase ASCII letters per word')
            if not math.isfinite(weight) or not 0 <= weight <= 1e100:
                raise ValueError('Invalid word cost')
            node = trie
            for c in reversed(word):
                if c not in node:
                    count += 1
                    if count > 1000000:
                        raise ValueError('Model exceeds one million trie nodes')
                    node[c] = {}
                node = node[c]
            node[None] = float(weight)
        queue = [(0, trie)]
        records = bytearray(struct.pack('<I', count))
        for label, node in queue:
            offset = len(queue)
            queue.extend((ord(k), value) for k, value in node.items() if k is not None)
            records.extend(struct.pack('<IIdB', offset, len(queue), node.get(None, math.inf), label))
        self._model = bytes(records)

    def split(self, text):
        if not isinstance(text, str):
            raise TypeError('Expected a string')
        if not text:
            return []
        if not text.isascii() or not text.isalpha() or len(text) > 500000:
            raise ValueError('Supply at most 500,000 ASCII letters')
        widths = _execute(self._model + text.lower().encode('ascii'))
        pieces = []
        i = 0
        for width in widths:
            if not 1 <= width <= 128:
                raise RuntimeError('Invalid token width')
            pieces.append(text[i:i+width])
            i += width
        if i != len(text):
            raise RuntimeError('Truncated segmentation')
        return pieces
