"""Score multiple BM25Okapi queries over a fixed corpus."""

from __future__ import annotations

import math
import os
import struct
import subprocess
from collections import Counter
from pathlib import Path

_MAX_BYTES = 16 * 1024 * 1024


class InvalidInput(RuntimeError):
    """An input record failed validation in the worker."""


def _engine() -> Path:
    path = os.getenv("RATTLE_BM25_BIN")

    if path:
        return Path(path).resolve()
    name = "_rattle_bm25_data"
    binary = Path(__file__).with_name(name) / "worker"
    if not binary.is_file():
        from importlib.metadata import distribution

        binary = Path(distribution("rattle-bm25").locate_file(name)) / "worker"
    return binary


def _send(request: bytearray) -> bytes:
    if not request:
        return b""
    binary = _engine()
    if not binary.is_file():
        raise FileNotFoundError("Install the wheel or set RATTLE_BM25_BIN")
    run = subprocess.run(
        [str(binary)], check=False, input=request, capture_output=True, timeout=120
    )
    if run.returncode == 2:
        raise InvalidInput("Rattle worker failed with exit code 2")
    if run.returncode:
        raise RuntimeError(f"Rattle worker failed with exit code {run.returncode}")
    return run.stdout


def _tokens(row: list[str] | tuple[str, ...]) -> None:
    if not isinstance(row, (list, tuple)) or any(not isinstance(t, str) for t in row):
        raise TypeError("Expected a list or tuple of string tokens")


class BM25Index:
    """Immutable corpus snapshot for batched BM25Okapi scoring.

    Use tokenized documents, k1=1.5, b=0.75 and epsilon=0.25. No tokenization
    or normalization is applied. Up to 100,000 documents, 100,000 distinct
    strings and 1,000,000 tokens total, with at least one token required.
    The Python index holds lengths, document frequencies and encoded postings.
    """

    def __init__(self, corpus: list[list[str]]):
        if not isinstance(corpus, (tuple, list)):
            raise TypeError("Expected a tokenized corpus")
        n = len(corpus)
        if not 1 <= n <= 100_000:
            raise ValueError("Expected 1 to 100000 documents")
        postings: dict[str, bytearray] = {}
        lengths = []
        total = 0
        for doc_id, doc in enumerate(corpus):
            _tokens(doc)
            total += len(doc)
            if total > 1_000_000:
                raise ValueError("At most 1000000 tokens")
            lengths.append(len(doc))
            for term, freq in Counter(doc).items():
                if term not in postings:
                    if len(postings) == 100_000:
                        raise ValueError("At most 100000 distinct tokens")
                    postings[term] = bytearray()
                postings[term].extend(struct.pack("<II", doc_id, freq))
        if total == 0:
            raise ValueError("Expected at least one token in the corpus")
        self._n = n
        self._lengths = struct.pack(f"<{n}I", *lengths)
        idfs = {}
        for term, pairs in postings.items():
            df = len(pairs) // 8
            idfs[term] = math.log(n - df + 0.5) - math.log(df + 0.5)
        # rank-bm25 replaces negative IDFs with epsilon times their corpus-wide mean.
        floor = 0.25 * (sum(idfs.values()) / len(idfs))
        self._records = {}
        for term, pairs in postings.items():
            weight = idfs[term] if idfs[term] >= 0 else floor
            self._records[term] = struct.pack("<Id", len(pairs) // 8, weight) + pairs

    def scores(self, queries: list[list[str]]) -> list[list[float]]:
        """Return one dense row per query in original document order.

        Up to 4,096 queries of at most 4,096 tokens each, one million scores
        and 16 MiB per request including repeated postings. Unknown tokens
        contribute zero. Repeated query terms contribute repeatedly.
        """
        if not isinstance(queries, (tuple, list)):
            raise TypeError("Expected tokenized queries")
        count = len(queries)
        if not count:
            return []
        if count > 4096 or count * self._n > 1_000_000:
            raise ValueError("Too many queries or output scores")
        request = bytearray(struct.pack("<IIII", 14, self._n + 1, 0, count))
        request.extend(self._lengths)
        start = len(request)
        for query in queries:
            _tokens(query)
            if len(query) > 4096:
                raise ValueError("Query length exceeds 4096")
            records = [self._records[t] for t in query if t in self._records]
            if len(request) + 4 + sum(map(len, records)) > _MAX_BYTES:
                raise ValueError("BM25 batch exceeds 16 MiB")
            request.extend(struct.pack("<I", len(records)))
            for record in records:
                request.extend(record)
        struct.pack_into("<I", request, 8, (len(request) - start) // 4)
        raw = _send(request)
        if len(raw) != count * self._n * 8:
            raise RuntimeError("Unexpected score count")
        return [list(row) for row in struct.iter_unpack(f"<{self._n}d", raw)]


__all__ = ["BM25Index"]
