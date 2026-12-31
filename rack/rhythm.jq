# One format 2, 3 or 4 fixture (keys, sliders and views; fixtures/README.md) as a C++ initialiser
# for Rhythm.cpp's self-test. A format 1 fixture is left out: the Probe plays those. The Makefile
# runs this one file at a time, as it does fixtures.jq, so a refused fixture stops the build. The
# format 3 fixtures (the effects, Session 16) are in since Session 18: the module has FX GATES,
# and its self-test holds them to each view's fx. A format 4 fixture (§20, Session 21) adds
# the second mark. A format 5 fixture (§21, ABI 16) adds the patterns: pattern, chain and copy,
# and the view's patterns on the end of its line. A format 7 fixture (§16, ABI 18) adds the
# shed and the weave's cloth on the end of the line; format 6 (ABI 17's colour) is retired. A
# format 8 fixture (§20, D193, ABI 20) is format 4 with param_end, a slider let go. A
# format 9 fixture (§13, D198, ABI 21) is format 5 with param_end and cell. A format 2 fixture may have no views (D153's
# swing fixtures, which start stopped and so cannot be format 1): an empty list.
# A format 10 fixture (§21, D214, D215, ABI 22) is format 9 with loop, remove and copy_from, and the
# loop on the end of its view's line.
# A format 11 fixture (§20, D231) is left out: it saves and loads between blocks, which the module does
# on a path of its own, and Rhythm.cpp's self-test opens a beat under a recording there.
def kind: {"play":5,"reset":2,"step":16,"prob":17,"swing":18,"length":19,"fx":23,"fxsound":24,"keep":26,"pattern":27,"chain":28,"copy":29,"key_down":32,"key_up":33,"param":34,"param_end":35,"cell":36,"loop":37,"remove":38,"copy_from":39}[.cmd]
  // error("a fixture command the Rhythm self-test does not know: \(.cmd)");
def value: if .cmd == "keep" then (.a * 65536 + .b) else (.value // .pattern // 0) end;
# `fx` names its step where the others name a track: the command's `a` either way.
def first: if .cmd == "fx" then .step elif .cmd == "loop" then .first elif .cmd == "copy_from" then .from else (.track // .key // .slider // 0) end;
def second: if .cmd == "fx" then 0 elif .cmd == "loop" then .last else (.step // 0) end;
# A fixture with a beat file (issue 140) starts from the beat: since issue 142 the module's
# self-test opens it through the module's own beat path (rhythm-beats.inc holds the text), so its
# file's name is the initialiser's last field, "" for the others.
if .format == 1 or .format == 11 then empty elif (.format != 2 and .format != 3 and .format != 4 and .format != 5 and .format != 7 and .format != 8 and .format != 9 and .format != 10) or .ticks_per_step != 96 then error("not fixture format 2, 3, 4, 5, 7, 8, 9 or 10") else
"{\"\(.name)\", \(.format), \(.seed), \(.mbpm), \(.steps),\n {"
+ ([.commands[] | "{\(.at),\(kind),\(first),\(second),\(value)}"] | join(","))
+ "},\n {"
+ ([.expect[] | split(" ") | if .[1] == "step" then "{0,\(.[0]),1,0,\(.[2]),0}"
     elif .[1] == "trig" then "{0,\(.[0]),2,\(.[2]),\(.[3]),0}" else error("a trace line that is not step or trig") end] | join(","))
+ "},\n {"
+ ([(.views // [])[] | "{\(.at),\(.view | @json)}"] | join(","))
+ "}, \(.beat // "" | @json)},"
end
