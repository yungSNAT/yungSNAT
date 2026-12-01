BEGIN {
  FS = "\t"
  llms_file = ARGV[2]
  readme_file = ARGV[3]
}
FILENAME == "-" {
  if ($1 == "LLMS") {
    in_llms[$3] = 1
  } else if ($1 == "README") {
    if ($2 == "active" && !($3 in seen)) {
      seen[$3] = 1
      order[++n_active] = $3
    } else if ($2 == "archived") {
      archived[$3] = 1
    }
  }
  next
}
FNR == 1 { in_fence = 0 }
{ sub(/\r$/, "") }
/^[ \t]*(```|~~~)/ { in_fence = !in_fence; next }
in_fence { next }
FILENAME == llms_file {
  rest = $0
  gsub(/`[^`]*`/, "", rest)
  while (match(rest, /https:\/\/github\.com\/yungSNAT\/[A-Za-z0-9._-]+/)) {
    raw = substr(rest, RSTART, RLENGTH)
    rest = substr(rest, RSTART + RLENGTH)
    sub(/^https:\/\/github\.com\/yungSNAT\//, "", raw)
    sub(/\.+$/, "", raw)
    sub(/\.git$/, "", raw)
    if (raw != "" && raw != "yungSNAT" && !(raw in llms_ref_seen)) {
      llms_ref_seen[raw] = 1
      llms_refs[++n_llms_refs] = raw
    }
  }
  next
}
FILENAME == readme_file {
  rest = $0
  while (match(rest, /(^|[^A-Za-z0-9_-])[Hh][Rr][Ee][Ff][ \t]*=[ \t]*[\042\047]https:\/\/github\.com\/yungSNAT\/[A-Za-z0-9._-]+[\042\047]/)) {
    raw = substr(rest, RSTART, RLENGTH)
    rest = substr(rest, RSTART + RLENGTH)
    sub(/^.*\//, "", raw)
    sub(/[\042\047]$/, "", raw)
    sub(/\.git$/, "", raw)
    if (raw != "" && raw != "yungSNAT" && !(raw in card_seen)) {
      card_seen[raw] = 1
      cards[++n_cards] = raw
    }
  }
}
END {
  for (i = 1; i <= n_cards; i++) {
    r = cards[i]
    if (!(r in archived) && !(r in seen)) {
      seen[r] = 1
      order[++n_active] = r
    }
  }
  if (n_active == 0) {
    print "EMPTY"
    exit 0
  }
  for (i = 1; i <= n_active; i++) {
    r = order[i]
    if (!(r in in_llms)) print "MISSING\t" r
  }
  for (i = 1; i <= n_llms_refs; i++) {
    r = llms_refs[i]
    if (!(r in seen) && !(r in archived)) print "EXTRA\t" r
  }
}
