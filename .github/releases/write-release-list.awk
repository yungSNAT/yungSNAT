{ marker = $0; sub(/\r$/, "", marker); sub(dated, stamp) }
marker == s {
  print
  cr = substr($0, length(s) + 1)
  while ((getline line < list) > 0) print line cr
  skip = 1
  next
}
marker == e { skip = 0 }
!skip
