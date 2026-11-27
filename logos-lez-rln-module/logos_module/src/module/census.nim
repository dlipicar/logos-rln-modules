## The call census (N-5d.7b; DECISIONS G656) [IMPL].
##
## The module's own counts, by point and key, kept on the module thread: `tally` adds one.
## At destroy `censusJson` merges them with the scaffold's (`lcn_provider_counts`, read after
## `lcn_provider_shutdown`) into one JSON object, `{point: {key: n}}`, which the destroy line
## carries. Names and counts only. A scaffold census that cannot be read is itself counted,
## as `census.scaffold_unread`, so a check sees it.

{.push raises: [], gcsafe.}

import std/[json, tables]

var counts {.threadvar.}: OrderedTable[string, CountTable[string]]

proc tally*(point, key: string) =
  ## One more at `point`, under `key`.
  counts.mgetOrPut(point, initCountTable[string]()).inc(key)

proc censusJson*(scaffold: string): string =
  ## The scaffold's counts (its JSON text) and the module's, as one object's text. A key
  ## both keep is summed.
  var all = newJObject()
  try:
    let doc = parseJson(scaffold)
    if doc.kind == JObject:
      all = doc
    else:
      tally("census", "scaffold_unread")
  except CatchableError:
    tally("census", "scaffold_unread")
  for point, keys in counts.pairs:
    var o = all{point}
    if o.isNil or o.kind != JObject:
      o = newJObject()
      all[point] = o
    for k, n in keys.pairs:
      o[k] = %(o{k}.getInt(0) + n)
  $all
