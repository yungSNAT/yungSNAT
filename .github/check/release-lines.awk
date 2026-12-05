{ sub(/\r$/, "") }
$0 == s { inside = 1; next }
$0 == e { inside = 0; next }
inside && $0 !~ /^- [0-9][0-9]? [A-Z][a-z][a-z] [0-9][0-9][0-9][0-9]: \[.+\]\(https:\/\/github\.com\/yungSNAT\/[[:alnum:]_.-]+\/releases\/tag\/[^()[:space:]]+\)$/ { print FNR "\t" $0 }
