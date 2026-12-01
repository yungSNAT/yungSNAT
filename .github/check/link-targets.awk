function emit(kind, raw,    val) {
  val = raw
  sub(/^[ \t]+/, "", val)
  sub(/[ \t]+$/, "", val)
  printf "%s\t%d\t%s\n", kind, NR, val
}
function scan_srcset(val, kind,    s, item, c) {
  s = val
  sub(/^[ \t]+/, "", s)
  sub(/[ \t]+$/, "", s)
  if (s == "") {
    emit(kind, "")
    return
  }
  while (s != "") {
    sub(/^[ \t]+/, "", s)
    if (match(tolower(s), /^data:[^ \t]*/)) {
      item = substr(s, 1, RLENGTH)
      s = substr(s, RLENGTH + 1)
      if (substr(item, length(item), 1) == ",") {
        sub(/,+$/, "", item)
        emit(kind, item)
        if (s ~ /^[ \t]*$/) {
          emit(kind, "")
          return
        }
        continue
      }
      emit(kind, item)
      c = index(s, ",")
      if (c == 0) return
      s = substr(s, c + 1)
      if (s ~ /^[ \t]*$/) {
        emit(kind, "")
        return
      }
      continue
    }
    c = index(s, ",")
    if (c == 0) {
      item = s
      s = ""
    } else {
      item = substr(s, 1, c - 1)
      s = substr(s, c + 1)
      if (s ~ /^[ \t]*$/) {
        sub(/[ \t].*$/, "", item)
        emit(kind, item)
        emit(kind, "")
        return
      }
    }
    sub(/[ \t].*$/, "", item)
    emit(kind, item)
  }
}
function scan_attr(line, attr, kind,    rest, re, q, val, i) {
  rest = line
  re = "(^|[^A-Za-z0-9_-])" attr "[ \t]*=[ \t]*[\042\047]"
  while (match(tolower(rest), re)) {
    q = substr(rest, RSTART + RLENGTH - 1, 1)
    rest = substr(rest, RSTART + RLENGTH)
    i = index(rest, q)
    if (i == 0) break
    val = substr(rest, 1, i - 1)
    rest = substr(rest, i + 1)
    if (attr == "srcset") {
      scan_srcset(val, kind)
    } else {
      emit(kind, val)
    }
  }
}
function scan_ref_def(line,    rest, i) {
  if (!match(line, /^[ ]?[ ]?[ ]?\[[^][]+\]:[ \t]*/)) return 0
  rest = substr(line, RSTART + RLENGTH)
  if (rest == "") {
    emit("link", "")
    return 1
  }
  if (substr(rest, 1, 1) == "<") {
    i = index(rest, ">")
    emit("link", i > 0 ? substr(rest, 2, i - 2) : "")
    return 1
  }
  sub(/[ \t].*$/, "", rest)
  emit("link", rest)
  return 1
}
function scan_md(line,    rest, p, kind, target, ch, depth, i, len, prev) {
  rest = line
  while ((p = index(rest, "](")) > 0) {
    kind = "link"
    prev = substr(rest, 1, p - 1)
    if (match(prev, /!\[[^][]*$/)) kind = "image"
    rest = substr(rest, p + 2)
    sub(/^[ \t]+/, "", rest)
    if (substr(rest, 1, 1) == "<") {
      i = index(rest, ">")
      if (i == 0) break
      target = substr(rest, 2, i - 2)
      rest = substr(rest, i + 1)
      emit(kind, target)
      continue
    }
    depth = 0
    len = length(rest)
    target = ""
    for (i = 1; i <= len; i++) {
      ch = substr(rest, i, 1)
      if (ch == "(") {
        depth++
      } else if (ch == ")") {
        if (depth == 0) break
        depth--
      } else if ((ch == " " || ch == "\t") && depth == 0) {
        break
      }
      target = target ch
    }
    emit(kind, target)
    rest = substr(rest, i + 1)
  }
}
{ sub(/\r$/, "") }
/^[ \t]*(```|~~~)/ { in_fence = !in_fence; next }
in_fence { next }
{
  if (scan_ref_def($0)) next
  line = $0
  gsub(/`[^`]*`/, "", line)
  scan_attr(line, "srcset", "image")
  scan_attr(line, "src", "image")
  scan_attr(line, "href", "link")
  scan_md(line)
}
