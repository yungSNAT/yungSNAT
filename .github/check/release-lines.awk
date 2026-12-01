{ sub(/\r$/, "") }
$0 == s { inside = 1; next }
$0 == e { inside = 0; next }
inside && $0 !~ /^- .*\), (1 download|(0|[2-9]|[1-9][0-9][0-9]?|[1-9][0-9]?[0-9]?(,[0-9][0-9][0-9])+) downloads)$/ { print FNR "\t" $0 }
