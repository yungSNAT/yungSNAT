{ sub(/\r$/, "") }
$0 == s { inside = 1; next }
$0 == e { inside = 0; next }
inside {
  tag = $0
  # Exclude character references in the path before stripping the query or fragment.
  if (sub(/^- [0-9][0-9]? [A-Z][a-z][a-z] [0-9][0-9][0-9][0-9]: \[([^][\\]|\\.)+\]\(https:\/\/github\.com\/yungSNAT\//, "", tag) &&
      tag !~ /^\.\.?\// && sub(/^[[:alnum:]_.-]+\/releases\/tag\//, "", tag) &&
      tag ~ /^([^()\\[:space:]]|\\[[:punct:]])+\)$/ &&
      tag !~ /^[^?#]*&([[:alpha:]][[:alnum:]]*|#[[:digit:]]+|#[xX][[:xdigit:]]+);/) {
    sub(/(\\)?[?#].*|\)$/, "", tag)
    gsub(/%2[eE]/, ".", tag)
    gsub(/%2[fF]/, "/", tag)
    if (tag != "" && tag !~ /\\|^\/|\/$|\/\/|(^|\/)\.\.?(\/|$)/) next
  }
  print FNR "\t" $0
}
