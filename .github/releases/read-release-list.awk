{ sub(/\r$/, "") }
$0 == e { exit }
inside
$0 == s { inside = 1 }
