; punkte.bas - C64 BASIC V2 with long variable names
;
; Purpose: C64 BASIC tells variables apart by their first two characters only: `points` and `point` would be the same variable (PO), and
;   names like `total` (contains TO) or `score` (contains OR) are split into keywords by the interpreter. As soon as a name is longer
;   than two characters and the commands are written separately, long, telling names work by themselves: the build maps each of them to
;   a unique pair of characters (here, for example, points -> PO, round -> RO, count% -> CO%, name$ -> NA$, box() -> BO(), fn square -> FN SQ).
;   The full mapping is in the build log and in build/punkte.vars.txt, the classic listing in build/punkte.classic.txt.
;
; What happens: build the project, load build/punkte.prg and start it with RUN. The program clears the screen (white text), adds up the
;   square numbers 1, 4 and 9 in a loop into `points` (14 per pass), prints three lines and then stays in an endless loop
;   (the STOP key ends it).
;
; Language features shown here:
;   - `@again:` and `@done:` are labels; `then @again` and `goto @done` jump there, the build assigns the line numbers
;     (10, 20, 30 ...). Labels do not count as variables.
;   - Comment lines starting with `;` are removed during the build and cost nothing in the program.
;   - Control characters inside quotes are written in curly braces: {clr} = clear screen, {wht} = white text.
;   - Names with type characters: `count%` is an integer variable, `name$` a string, `box(...)` an array and `fn square` a function
;     defined with `def fn`. Keywords need blanks around them so that they do not run into names.
print "{clr}{wht}long names on the c64"
; array with the indexes 0..3; 1..3 are used (one square number each)
dim box(3)
; function "square"; `value` is only the placeholder for the argument
def fn square(value) = value * value
; count% counts the printed lines, name$ starts every line; points begins with 0 without an assignment
count% = 0 : name$ = "hero"

@again:
; inner loop: squares 1, 4, 9; the sum is never reset and grows over the passes to 14, 28, 42
for round = 1 to 3
  box(round) = fn square(round)
  points = points + box(round)
next round
count% = count% + 1
print name$; " round"; count%; " points"; points
; repeat three times
if count% < 3 then @again
@done:
; endless loop, so that "READY." does not overwrite the screen
goto @done
