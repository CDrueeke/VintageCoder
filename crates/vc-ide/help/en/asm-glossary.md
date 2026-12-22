# Assembler: glossary

The terms of the manual in brief.

| Term | Meaning |
|---|---|
| accumulator | register A, with which most calculations are done |
| addressing mode | the way an instruction finds its operand, for example immediate (`#$01`) or indexed (`$0400,x`) |
| assembler | the program that translates source code into machine code |
| bank | a memory area that can be switched into the same addresses as another one |
| BASIC stub | a BASIC line with `SYS`, so that `RUN` starts the machine program |
| build | the run that turns source code into the finished files |
| byte, word | 8 bits and 16 bits; a word is stored with the low byte first |
| carry | the flag for the carry in addition, subtraction, comparison and shifting |
| clock cycle | one clock of the processor; the duration of an instruction is counted in cycles |
| constant | a name for a value that does not change |
| directive | an instruction to the assembler itself, starting with a period |
| flag | a single bit in the status register, such as carry, zero or negative |
| forward reference | a name that is used before it is defined |
| include | inserting another file at a place |
| index register | X and Y (also Z on the 45GS02), which are added to an address |
| label | a name for the address at a place |
| listing | the output with address, bytes and source side by side |
| machine code | the bytes the processor executes |
| macro | a named piece of source code, with parameters, that is inserted at each call |
| mnemonic | the short form of an instruction, such as `lda` |
| opcode | the first byte of an instruction (on the 45GS02 also with prefixes) that fixes instruction and addressing mode |
| operand | the value or address an instruction works with |
| pass | one complete run through the source; the assembler makes several until all addresses are fixed |
| program counter | the address of the next instruction; `*` in the source |
| register | a storage place inside the processor |
| scope | a region of validity for names, written with `{ }` |
| segment | a contiguous memory area with its own start address |
| stack | the memory in page 1 (`$0100`-`$01FF`) onto which return addresses and saved registers go |
| stack pointer | the register that gives the current place in the stack |
| symbol | a name with a value: label, constant or variable |
| two's complement | the representation of negative numbers; `-1` is `$FF` as a byte |
| variable | a name whose value may change during translation (`.var`) |
| zero page | the first 256 bytes (`$00`-`$FF`), with shorter and faster instructions |

See also: [Basics of the CPU](help:asm-cpu-basics), [conventions](help:asm-conventions).
