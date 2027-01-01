# Method index

The first method in each row is the default. Select a method explicitly when an API has more than one operation. Package links identify the standalone revision used as a base. [Six local workers add checked helpers](ASSURANCE.md). See [example requests and results](../rattle_interop/examples.json) and [file hashes](../rattle_interop/catalog.json).

| Package | Methods | Special support | Purpose |
|---|---|---|---|
| [a1](https://github.com/daeyoungryu/rattle-a1/tree/0680044febfa35788b8cb0478255cae5ad5a1f4c) | `coordinates_to_tuples`, `cells_to_addresses` | — | Convert Excel A1 cell references and row-column pairs in batches |
| [bm25](https://github.com/daeyoungryu/rattle-bm25/tree/3c3b7dbdd2bba9e95dfc90d39cb3aa4e920e2312) | `scores` | — | Score multiple BM25Okapi queries over a fixed corpus |
| [chrf](https://github.com/daeyoungryu/rattle-chrf/tree/bb635f1ac63157a3d4e12bdf0d98fc62aaf2b1c7) | `chrf_batch` | — | Sentence-level chrF2 translation scores for Unicode text |
| [cron](https://github.com/daeyoungryu/rattle-cron/tree/3858acfa8d59de3bbf5da6a5e7d9eca8b3e9094c) | `cron_matches` | — | Evaluate numeric five-field schedules at explicit datetimes |
| [dag](https://github.com/daeyoungryu/rattle-dag/tree/6757f89732c948dae88eb5ec062a072c7a7284bd) | `dependency_layers` | — | Group integer jobs into parallel dependency layers |
| [dict-trie](https://github.com/daeyoungryu/rattle-dict-trie/tree/b47fa207db9790b523a21871ccf693ed16bd8c37) | `lookup_many` | [Native bindings](../native/dict-trie) | Batched dictionary lookup within a bounded Levenshtein distance |
| [dtw](https://github.com/daeyoungryu/rattle-dtw/tree/0e9780eb15d382a9e5b67f1d87860ad9a04a6995) | `distance` | [Rust and C](../include/portable.h) | Linear-memory dynamic time warping distance for unsigned integer series |
| [edit](https://github.com/daeyoungryu/rattle-edit/tree/6b767bc1ca57260a2e320ea05b89f299e2e7ea2a) | `edit_distance_batch` | [Rust and C](../include/portable.h), [Text scores](../include/text_core.h) | Batch Levenshtein distance on Unicode strings |
| [flexpolyline](https://github.com/daeyoungryu/rattle-flexpolyline/tree/f9d494efcdc49a87540e4930c44145eba26e6254) | `encode` | — | Encode 2D and 3D tracks in Flexible Polyline version 1 |
| [frechet](https://github.com/daeyoungryu/rattle-frechet/tree/0a2007044f2b9e644bb454f46fc69c65f6ec3243) | `frechet_batch`, `frechet_tracks_batch` | — | Discrete Fréchet distances for integer and floating-point paths |
| [greatcircle](https://github.com/daeyoungryu/rattle-greatcircle/tree/20d84a44e77f83734da5c3be77fe0d571aae5c5d) | `great_circle_km` | — | Batch spherical distance in kilometres for latitude and longitude pairs |
| [intervals](https://github.com/daeyoungryu/rattle-intervals/tree/3bfcbc71b106676e3de7edda9c229f9355e81089) | `merge_intervals` | — | Merge strictly overlapping, half-open integer intervals |
| [isodate](https://github.com/daeyoungryu/rattle-isodate/tree/0ecf160e3ff82d35fc9f36bda28c63d412246786) | `parse_dates` | — | Batch validation and parsing of YYYY-MM-DD dates |
| [julian](https://github.com/daeyoungryu/rattle-julian/tree/d18b13c028f52f535f92307cc2e46d2f6c95f761) | `julian_days` | — | Convert Gregorian dates to Julian dates at midnight |
| [keywords](https://github.com/daeyoungryu/rattle-keywords/tree/7a1e79a59f750d239894265ad310343c77ac0d92) | `extract_keywords` | — | Find case-sensitive ASCII whole-word keywords |
| [knapsack](https://github.com/daeyoungryu/rattle-knapsack/tree/f08f5e3f713e251a1a92a93cd3a6c7cbdecdd86b) | `solve` | [Native bindings](../native/knapsack) | Exact zero-one knapsack with deterministic reconstruction of the selected items |
| [lcs](https://github.com/daeyoungryu/rattle-lcs/tree/1fdd586bed44472cfde50068a50268e25ea82d2d) | `lcs_length_batch`, `lcsseq_batch`, `rouge_l_batch` | [Text scores](../include/text_core.h) | Unicode longest common subsequences and token-level ROUGE-L |
| [leb128](https://github.com/daeyoungryu/rattle-leb128/tree/78b6b2a8aa3aa7762c0d9d8e33804bcbe867f9d2) | `encode_unsigned` | — | Encode unsigned 32-bit integers into one canonical LEB128 stream |
| [lttb](https://github.com/daeyoungryu/rattle-lttb/tree/8b4948176d6e91e9f99907d02bfd7987928bf928) | `downsample` | [Native bindings](../native/lttb), NumPy | Largest-triangle downsampling for integer-valued time series in NumPy arrays |
| [luhn](https://github.com/daeyoungryu/rattle-luhn/tree/3f12d1f601197a9d50101dcb5e07e53907bab10d) | `valid_check_digits` | [Rust and C](../include/portable.h) | Validate batches of decimal check digits with the Luhn algorithm |
| [maxrects](https://github.com/daeyoungryu/rattle-maxrects/tree/0a72c6ced3045cb119b46002ec7bc5566d303a27) | `pack_rectangles` | — | Single-bin MaxRects packing with optional rotation |
| [metaphone](https://github.com/daeyoungryu/rattle-metaphone/tree/84ebceadef802037eff4562ae7db4c771506c75b) | `encode_many` | [Native bindings](../native/metaphone) | Batch Double Metaphone key pairs for lowercase ASCII words |
| [ngram](https://github.com/daeyoungryu/rattle-ngram/tree/8e471e2d247dfa1b605a4cf841ba9a4b2771d18f) | `compare_many` | [Native bindings](../native/ngram) | Batched multiset similarity of padded Unicode trigrams |
| [pfzy](https://github.com/daeyoungryu/rattle-pfzy/tree/399a705073daafe8b3212319b41909b478d4752b) | `rank_many` | [Native bindings](../native/pfzy) | Batch fuzzy matching with scores and highlight positions for ASCII labels |
| [pmtiles](https://github.com/daeyoungryu/rattle-pmtiles/tree/388ceba76a0f6d4f07223e54ba53cc5aade45220) | `tile_ids` | [Rust and C](../include/portable.h) | Batch Hilbert tile IDs for PMTiles v3 coordinates |
| [polyline](https://github.com/daeyoungryu/rattle-polyline/tree/c0697ff79421886949530bdae4b478d7b381eae7) | `encode` | — | Encode latitude and longitude tracks as Google-style polyline strings |
| [pyjarowinkler](https://github.com/daeyoungryu/rattle-pyjarowinkler/tree/9cd65b43becc6e356b260cb515f690e45337012a) | `similarities` | [Native bindings](../native/pyjarowinkler) | Batched Unicode Jaro-Winkler similarity with Python rounding |
| [pymannkendall](https://github.com/daeyoungryu/rattle-pymannkendall/tree/194c4497baf12a71d9867bea363fbd4b3a3e2b1d) | `sens_slope_many` | [Native bindings](../native/pymannkendall), NumPy | Batch Sen slopes and Conover intercepts for regularly sampled series |
| [qrmask](https://github.com/daeyoungryu/rattle-qrmask/tree/2024c4ae700fb78062bbe17d88ff103e53df9b6d) | `qr_penalties_batch` | — | Score precomputed QR mask matrices in batches |
| [rainflow](https://github.com/daeyoungryu/rattle-rainflow/tree/503bdd3d1ecf0e9f656f8cfc2c487bbfaf134b0c) | `extract_cycles` | — | Rainflow cycle counting for integer time series |
| [runs](https://github.com/daeyoungryu/rattle-runs/tree/1a814c75fff59b37bdef76c3baaa87e0c1a93290) | `consecutive_groups` | — | Find consecutive integer groups in input order |
| [sort](https://github.com/daeyoungryu/rattle-sort/tree/bbb01f4f1123100b31f8ac7c310a5e703e751b4a) | `natural_labels`, `sort_releases` | — | Stable sorting for numeric label suffixes and release triples |
| [treeedit](https://github.com/daeyoungryu/rattle-treeedit/tree/00196547869b79276391b2178bfe6ed281810a35) | `tree_edit_batch` | — | Unit-cost edit distance between ordered labelled trees |
| [triangles](https://github.com/daeyoungryu/rattle-triangles/tree/91e861170e5f3fa390b1b9bbeb7a280f7a21e9e3) | `triangle_counts` | — | Count triangles per vertex in simple undirected graphs |
| [tripy](https://github.com/daeyoungryu/rattle-tripy/tree/c0dcc348519a8e62724136c9a73f204a0fb38b14) | `triangulate` | [Native bindings](../native/tripy) | Ear-clipping triangulation of simple integer polygons with area checks |
| [visvalingamwyatt](https://github.com/daeyoungryu/rattle-visvalingamwyatt/tree/8acbabc8bccf967b900ec726c018a835c6f57bc0) | `thresholds` | [Native bindings](../native/visvalingamwyatt) | Visvalingam-Whyatt effective area thresholds for integer paths |
| [wordninja](https://github.com/daeyoungryu/rattle-wordninja/tree/63ba1f0f3ba24a4be00c20099ed2bb352e88d24b) | `split` | — | Minimum-cost segmentation of joined ASCII words with a user-supplied vocabulary |
