{ sub(/\r$/, "") }
$0 == s { ns++; if (ne) bad = 1; next }
$0 == e { ne++; next }
strict && (index($0, "releases:start") || index($0, "releases:end")) { bad = 1 }
END { exit !(ns == 1 && ne == 1 && !bad) }
