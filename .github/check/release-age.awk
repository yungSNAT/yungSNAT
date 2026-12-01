function day(y, m, d) {
  y -= m <= 2
  m += m > 2 ? -3 : 9
  return y * 365 + int(y / 4) - int(y / 100) + int(y / 400) + int((153 * m + 2) / 5) + d
}
{
  for (rest = $0; match(rest, /counts as of [0-9][0-9]? [A-Z][a-z][a-z] [0-9][0-9][0-9][0-9]/); rest = substr(rest, RSTART + RLENGTH)) {
    n++
    split(substr(rest, RSTART + 13, RLENGTH - 13), f, " ")
    mon = index("JanFebMarAprMayJunJulAugSepOctNovDec", f[2])
    if (mon % 3 != 1) bad = 1
    counted = day(f[3], (mon + 2) / 3, f[1])
  }
}
END {
  if (n != 1 || bad || today !~ /^[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]$/) exit 1
  split(today, t, "-")
  print day(t[1], t[2] + 0, t[3] + 0) - counted
}
