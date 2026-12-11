#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Minimaler 6502-Assembler für driver.asm -> driver.bin (Rohcode ab $3000, ohne Ladeköpfe).
Aufruf: python3 assemble.py driver.asm driver.bin"""
import re, sys

OPS = {
    'LDA': {'imm': 0xA9, 'zp': 0xA5, 'abs': 0xAD, 'indy': 0xB1, 'absx': 0xBD, 'absy': 0xB9},
    'STA': {'zp': 0x85, 'abs': 0x8D, 'indy': 0x91, 'absx': 0x9D, 'absy': 0x99},
    'LDX': {'imm': 0xA2, 'zp': 0xA6, 'abs': 0xAE},
    'LDY': {'imm': 0xA0, 'zp': 0xA4, 'abs': 0xAC},
    'STX': {'zp': 0x86, 'abs': 0x8E},
    'STY': {'zp': 0x84, 'abs': 0x8C},
    'CMP': {'imm': 0xC9, 'zp': 0xC5, 'abs': 0xCD},
    'CPX': {'imm': 0xE0, 'zp': 0xE4},
    'CPY': {'imm': 0xC0, 'zp': 0xC4},
    'AND': {'imm': 0x29, 'zp': 0x25},
    'ORA': {'imm': 0x09, 'zp': 0x05, 'abs': 0x0D},
    'EOR': {'imm': 0x49},
    'ADC': {'imm': 0x69, 'zp': 0x65},
    'SBC': {'imm': 0xE9, 'zp': 0xE5},
    'INC': {'zp': 0xE6, 'abs': 0xEE},
    'DEC': {'zp': 0xC6, 'abs': 0xCE},
    'LSR': {'acc': 0x4A},
    'ASL': {'acc': 0x0A},
    'TYA': {'imp': 0x98}, 'TAY': {'imp': 0xA8}, 'TAX': {'imp': 0xAA}, 'TXA': {'imp': 0x8A},
    'PHA': {'imp': 0x48}, 'PLA': {'imp': 0x68},
    'CLC': {'imp': 0x18}, 'SEC': {'imp': 0x38}, 'INY': {'imp': 0xC8}, 'INX': {'imp': 0xE8},
    'DEY': {'imp': 0x88}, 'DEX': {'imp': 0xCA}, 'RTS': {'imp': 0x60}, 'SEI': {'imp': 0x78}, 'CLI': {'imp': 0x58},
    'JSR': {'abs': 0x20}, 'JMP': {'abs': 0x4C, 'ind': 0x6C},
    'BEQ': {'rel': 0xF0}, 'BNE': {'rel': 0xD0}, 'BCC': {'rel': 0x90}, 'BCS': {'rel': 0xB0},
    'BMI': {'rel': 0x30}, 'BPL': {'rel': 0x10},
}

def parse_val(tok, labels, final):
    tok = tok.strip()
    if tok.startswith('<') or tok.startswith('>'):
        v = parse_val(tok[1:], labels, final)
        return (v & 0xFF) if tok[0] == '<' else (v >> 8) & 0xFF
    if '+' in tok and not tok.startswith('$'):
        base, off = tok.rsplit('+', 1)
        return parse_val(base, labels, final) + parse_val(off, labels, final)
    if tok.startswith('$'):
        return int(tok[1:], 16)
    if re.fullmatch(r'\d+', tok):
        return int(tok)
    if tok in labels:
        return labels[tok]
    if final:
        raise SystemExit(f'unbekanntes Label: {tok}')
    return 0

def run(lines, labels, final):
    pc, out = 0x3000, bytearray()
    for raw in lines:
        line = raw.split(';')[0].rstrip()
        if not line.strip():
            continue
        m = re.match(r'^([A-Za-z_]\w*):', line)
        if m:
            labels[m.group(1)] = pc
            line = line[m.end():]
        line = line.strip()
        if not line:
            continue
        if line.startswith('.org'):
            pc = int(line.split()[1].lstrip('$'), 16); continue
        if line.startswith('.str'):
            s = re.search(r'"(.*)"', line).group(1).encode('ascii')
            out += s; pc += len(s); continue
        if line.startswith('.byte'):
            b = bytes(parse_val(x, labels, final) for x in line[5:].split(','))
            out += b; pc += len(b); continue
        parts = line.split(None, 1)
        mn = parts[0].upper(); arg = parts[1].strip() if len(parts) > 1 else ''
        ops = OPS[mn]
        if not arg:
            out.append(ops['imp']); pc += 1; continue
        if arg.upper() == 'A':
            out.append(ops['acc']); pc += 1; continue
        if arg.startswith('#'):
            out += bytes([ops['imm'], parse_val(arg[1:], labels, final)]); pc += 2; continue
        if re.fullmatch(r'\(.*\),\s*[Yy]', arg):
            out += bytes([ops['indy'], parse_val(arg[1:arg.index(')')], labels, final)]); pc += 2; continue
        if re.fullmatch(r'\(.*\)', arg) and 'ind' in ops:
            v = parse_val(arg[1:-1], labels, final)
            out += bytes([ops['ind'], v & 0xFF, v >> 8]); pc += 3; continue
        if re.fullmatch(r'.*,\s*[Yy]', arg) and 'absy' in ops:
            v = parse_val(arg.rsplit(',', 1)[0], labels, final)
            out += bytes([ops['absy'], v & 0xFF, v >> 8]); pc += 3; continue
        if re.fullmatch(r'.*,\s*[Xx]', arg):
            v = parse_val(arg.rsplit(',', 1)[0], labels, final)
            out += bytes([ops['absx'], v & 0xFF, v >> 8]); pc += 3; continue
        if 'rel' in ops:
            target = parse_val(arg, labels, final)
            off = target - (pc + 2)
            if final and not -128 <= off <= 127:
                raise SystemExit(f'Sprung zu weit: {arg}')
            out += bytes([ops['rel'], off & 0xFF]); pc += 2; continue
        v = parse_val(arg, labels, final)
        if 'abs' not in ops and 'zp' not in ops: raise SystemExit(f'Operand? {mn} {arg}')
        if 'zp' in ops and re.fullmatch(r'\$[0-9A-Fa-f]{2}', arg):
            out += bytes([ops['zp'], v]); pc += 2
        else:
            out += bytes([ops['abs'], v & 0xFF, v >> 8]); pc += 3
    return out

src = open(sys.argv[1]).read().splitlines()
labels = {}
run(src, labels, False)
code = run(src, labels, True)
open(sys.argv[2], 'wb').write(code)
with open(sys.argv[2] + '.labels', 'w') as f:
    for k, v in sorted(labels.items()):
        f.write(f'{k}={v:04X}\n')
print(f'{len(code)} Bytes')
