# What the checks cover

**37 packages, 42 example requests, 41 local functions and 140 postconditions.** Each catalog worker calls at least one checked helper. The proof scope is local. None of these results establishes the correctness of an entire package.

Six workers in this checkout extend the corresponding standalone snapshot. The catalog keeps the original commit and upstream_source_sha256 next to the current source_sha256 for each. Their public Python adapters and wire formats are unchanged.

| Worker | Newly checked | Outside that proof |
|---|---|---|
| a1 | Decode a column letter and advance one decimal row digit | Entire address grammar and inverse conversion |
| bm25 | Accept exactly positive term counts up to document length | Ranking, IDF and floating-point scores |
| greatcircle | Select the latitude or longitude bound for each slot | Coordinates, trigonometric functions and distance |
| isodate | February from the supplied remainders, month lengths for all 12 months | Computing the remainders, parsing the date and constructing objects |
| sort | Append a digit to a bounded numeric component | Parsing an entire label and stability of ordering |
| triangles | Orient a single edge or drop a self-loop | Deduplication and the final per-node counts |

- Source verification checks the pinned worker and Python adapter bytes against the catalog. It does not establish that an arbitrary download is trustworthy.
- API examples exercise specific inputs on each backend. Passing examples is evidence about those inputs.
- A Rattle build with --proved checks declared proof obligations. For example, DTW checks the absolute difference of two values. That property alone does not prove optimality of the full alignment. The knapsack helper checks a choice between two scores. It does not prove the reconstructed list is globally optimal.
- Each postcondition was replaced individually by a contradiction in an isolated copy. All 140 changes were rejected with an unproved goal in the corresponding function. This tests that the declarations participate in the check. It does not measure how complete the declarations are.
- Standard Rust builds, external language bindings, input parsers, deployment settings and the optional router have their own test requirements. An external caller must preserve the input domain. A shape-based speed decision requires equivalent outputs and errors on the selected domain.

## Reproduce from the checkout

~~~sh
python3 tools/check_contracts.py --list all
python3 tools/check_contracts.py dtw
# Optional full run, including unchanged builds and one negative control per clause
python3 tools/check_contracts.py all
~~~

The last two commands require the pinned Rattle toolchain. Tests use private temporary directories and discard the changed sources immediately. Infrastructure errors and parsing errors do not count as successful rejections.

## Catalog snapshots

| Package | Checked local functions | Postconditions |
|---|---|---:|
| a1 | [column_digit](../rattle_interop/kernels/a1.rt#L10), [row_step](../rattle_interop/kernels/a1.rt#L21) | 8 |
| bm25 | [valid_frequency](../rattle_interop/kernels/bm25.rt#L10) | 3 |
| chrf | [clipped](../rattle_interop/kernels/chrf.rt#L47) | 2 |
| cron | [matches](../rattle_interop/kernels/cron.rt#L48) | 4 |
| dag | [advance](../rattle_interop/kernels/dag.rt#L50) | 3 |
| dict-trie | [minimum](../rattle_interop/kernels/dict-trie.rt#L10) | 2 |
| dtw | [gap](../rattle_interop/kernels/dtw.rt#L9) | 2 |
| edit | [edit](../rattle_interop/kernels/edit.rt#L49) | 3 |
| flexpolyline | [digit](../rattle_interop/kernels/flexpolyline.rt#L10) | 3 |
| frechet | [step](../rattle_interop/kernels/frechet.rt#L55) | 6 |
| greatcircle | [degree_limit](../rattle_interop/kernels/greatcircle.rt#L10) | 5 |
| intervals | [overlaps](../rattle_interop/kernels/intervals.rt#L52) | 2 |
| isodate | [february](../rattle_interop/kernels/isodate.rt#L10), [month_end](../rattle_interop/kernels/isodate.rt#L21) | 18 |
| julian | [february](../rattle_interop/kernels/julian.rt#L47) | 4 |
| keywords | [slot](../rattle_interop/kernels/keywords.rt#L52) | 9 |
| knapsack | [take](../rattle_interop/kernels/knapsack.rt#L9) | 2 |
| lcs | [value](../rattle_interop/kernels/lcs.rt#L54), [direction](../rattle_interop/kernels/lcs.rt#L67) | 7 |
| leb128 | [tag](../rattle_interop/kernels/leb128.rt#L48) | 3 |
| lttb | [extra](../rattle_interop/kernels/lttb.rt#L9) | 2 |
| luhn | [doubled](../rattle_interop/kernels/luhn.rt#L45) | 3 |
| maxrects | [improves](../rattle_interop/kernels/maxrects.rt#L49) | 3 |
| metaphone | [bounded](../rattle_interop/kernels/metaphone.rt#L7) | 2 |
| ngram | [common](../rattle_interop/kernels/ngram.rt#L9) | 2 |
| pfzy | [penalty](../rattle_interop/kernels/pfzy.rt#L9) | 2 |
| pmtiles | [order](../rattle_interop/kernels/pmtiles.rt#L9) | 5 |
| polyline | [digit](../rattle_interop/kernels/polyline.rt#L10) | 3 |
| pyjarowinkler | [prefix](../rattle_interop/kernels/pyjarowinkler.rt#L9) | 2 |
| pymannkendall | [span](../rattle_interop/kernels/pymannkendall.rt#L9) | 2 |
| qrmask | [run_increment](../rattle_interop/kernels/qrmask.rt#L48) | 3 |
| rainflow | [turn](../rattle_interop/kernels/rainflow.rt#L49), [closes](../rattle_interop/kernels/rainflow.rt#L62) | 6 |
| runs | [consecutive](../rattle_interop/kernels/runs.rt#L51) | 3 |
| sort | [append_digit](../rattle_interop/kernels/sort.rt#L10) | 4 |
| treeedit | [best](../rattle_interop/kernels/treeedit.rt#L52) | 3 |
| triangles | [direction](../rattle_interop/kernels/triangles.rt#L10) | 3 |
| tripy | [above](../rattle_interop/kernels/tripy.rt#L10) | 2 |
| visvalingamwyatt | [floor](../rattle_interop/kernels/visvalingamwyatt.rt#L11) | 2 |
| wordninja | [prior](../rattle_interop/kernels/wordninja.rt#L9) | 2 |

## Additional text worker

The optional [text worker](../text-worker/src/main.rt) declares four more postconditions across two local functions. It is counted separately from the catalog. Its host Rust implementation and JNI bridge have no inherited proof guarantee.
