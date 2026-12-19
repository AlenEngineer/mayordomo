# Roadmap

## Root causes

Ranked for fixing, the first is next, as CONTRIBUTING.md's "Findings and root causes" orders
them. Each is a `type:root` issue, labelled `scheduled` once it is listed here.

1. #54 No web module owns each `/api` route, so every caller writes its own request (score 6; #33, #37, #44)
2. #55 Facts derived from the setup ("same person", "can't sign in") are computed inside each view (score 4; #35, #36)
3. #56 "One request per action" lives in `Action`; form submits bypass it (score 4; #32)
4. #57 The root layout holds what each page should declare (signed in, width) (score 4; #34, #38)
5. #58 A TS type and its runtime list/defaults are written apart; typecheck can't see drift (score 4; #39, #43)
6. #59 Search visibility and its reset aren't derived from card data (score 3; #42, #45)
7. #60 dev.sh judges its children by copies (ports, key rule) and a proxy (any listener), not by the children (score 3; #47, #48, #50)
8. #61 No layer owns the words an officer reads on failure: the server's are English, the framework's untranslated (score 2; #31)
9. #62 `#lib/…` is the import style but nothing writes or checks it; 51 relative imports remain (score 2; #40)
10. #63 Tests make temp dirs with no drop guard; cleanup runs after asserts that can panic (score 1; #41)
11. #64 No script rejects an argument it doesn't know (score 1; #49)
12. #65 A kind-based area (manifests) is listed by path, so a new manifest lands by directory (score 1; #51)
13. #66 The README restates dev.sh's behaviour; the fix commit updated only the script (score 1; #52)
14. #67 The scripts need bash 4.0–5.1 and Linux; nothing states it and CI can't see below it (score 1; #53)
15. #68 "Worse than main" is applied to structure inconsistently, and must-fix fixes create new findings (process, PRs #30 and #46; why #33, #43, #45, #52 and #53 were filed, not fixed)
16. #69 A rewrite scoped to "same pages" carried main's copies and filed them (process, PR #30; why #35, #36, #37, #39 and #44 were carried)
