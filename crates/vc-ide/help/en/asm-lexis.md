# Assembler: source code and lexical rules

**Lexical rules** say which characters a program consists of and how the assembler puts them together into words. The rules here apply to every line.

## The file

Source code is plain text, preferably **UTF-8 without BOM** with LF line endings. The development environment saves it this way. When reading, a BOM, the line endings CR LF and CR, and files in Windows-1252 are accepted too. UTF-16 is rejected as a binary file.

The usual extension is `.asm`, for included parts also `.inc`.

## A line

```text
[label:]  [instruction or directive  [operand]]  [; comment]
```

- A line holds at most **one** label and **one** instruction. There is no separator for several instructions.
- There is no continuation line; every line is complete in itself.
- Indentation is free. Spaces and tabs count the same.
- There must be at least one space between instruction and operand: `lda#5` is an unknown instruction (**E205**).
- Directives start with a period. `{` and `}` open and close a [scope](help:asm-macros); nothing may follow `{` on the line.

```asm
start:  lda #5          ; label, instruction, operand, comment
        sta $d020       // a comment can start like this too
loop:dex                ; no space is needed after the colon
        bne loop
;= a9 05 8d 20 d0 ca d0 fd
```

## Comments

A comment starts with `;` or `//` and runs to the end of the line. Inside quotation marks both are ordinary text. There are no block comments such as `/* ... */`.

```asm
        .byte "a;b//c"  ; five characters of text and a semicolon
;= 61 3b 62 2f 2f 63
```

## Names

Names of labels, constants, variables and macros consist of letters, digits, `_` and `.`. They do not start with a digit. Accented letters such as `é` are allowed too; for source code that others read, `a` to `z` are the safe choice.

| What | Upper/lower case |
|---|---|
| instructions (`lda` = `LDA`) | does not matter |
| directives (`.byte` = `.BYTE`) | does not matter |
| macro names | does not matter |
| built-in functions (`abs` = `ABS`) | does not matter |
| labels, constants, variables, your own functions | **is distinguished** |

```asm
start:  nop
Start:  nop
        jmp Start           ; not the same label as start
;= ea ea 4c 01 c0
```

A period at the beginning turns a label into a **local** label, a period in the middle separates scope and name (`init.loop`), see [labels and scopes](help:asm-macros). The name of an instruction is allowed as a label if the colon follows (`lda:`); it is confusing all the same.

The names `a` and `q` have a special role: as an operand, `a` means the register A. So a label called `a` cannot be used as the operand of an instruction without an accumulator form (**E206**). The same applies to `q` on the 45GS02 (MEGA65). The other CPUs have no Q register: there `q` is an ordinary name, so `asl q` means the address `q`. If no `q` is defined, the assembler reports **E206**.

```asm error
a = 1
 lda a
```

```text
error[E206]: "a" is the register A (accumulator) here
```

## Assignments

`name = expression` stands alone on the line (without a label in front) and defines a constant. The same name may be defined a second time with the same value; with a different value the assembler reports **E204**. `*= address` sets the program counter, so it is another way of writing `.org`.

The compound forms `+= -= *= /= %= &= |= ^= <<= >>=` are meant for variables from `.var`, see [directives](help:asm-directives):

```asm
.var n = 3
n += 2
n <<= 1
        .byte n
;= 0a
```

## Numbers and characters

The ways of writing numbers (`255`, `$ff`, `0xff`, `%1010`, decimal fractions) are described under [expressions](help:asm-expr). A leading zero does **not** make a number octal: `010` is ten.

A character in single quotation marks is a number, namely its Unicode code point. For ASCII characters this is the ASCII value.

```asm
        .byte 'a', ';', '"', '''
;= 61 3b 22 27
```

## Strings

Strings are written in double quotation marks and appear only with data and text directives, not in expressions. They have **no** escape sequences: `"\n"` is the two characters `\` and `n`. You write a quotation mark itself as the number 34. If there is one inside the string (`"a""b"`, or `"a" "b"` without a comma), the assembler reports **E208**.

```asm
        .byte "say ", 34, "a\n", 34
;= 73 61 79 20 22 61 5c 6e 22
```

Characters outside ASCII are stored by `.byte` as their UTF-8 bytes, so `é` gives two bytes. For the character sets of the computers and for control characters such as `{clr}` there are the [text directives](help:asm-text).

## Operands and commas

You separate several values with commas. Commas in brackets or in quotation marks do not separate. A comma at the end of the line is an error (**E202**). The forms of instruction operands are described under [addressing modes](help:assembler).

```asm
        .byte 1, max(2, 3), "x,y"
;= 01 03 78 2c 79
```

See also: [Expressions](help:asm-expr), [directives](help:asm-directives), [errors and warnings](help:asm-errors).
