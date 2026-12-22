---
id: hardware
titel: Real hardware
reihenfolge: 20
stufe: Advanced
zeit: 45 minutes
siehe_auch: [bauen-starten, debugger, disketten, systeme, tests]
referenz: [mega65-hardware, mega65, settings, debugger, tests]
teil: Part V: Disks, systems, hardware
i18n_status: maschinell
i18n_quelle: 6c085448b617
---

# Real hardware

**Goal:** You run your programs not only in the emulator but on a real **MEGA65** or on an **Ultimate 64 / Ultimate II+**, and you know what works over which connection.

This chapter is **advanced**: You should be able to build a program and run it in the emulator (see [Build and run](kapitel:bauen-starten)).

## What you need

**For the MEGA65 over Ethernet** (starting and disks):

- core 0.96 or newer,
- DIP switch 2 set to ON,
- the file `ETHLOAD.M65` in the root directory of the SD card,
- a network cable; MEGA65 and computer in the same network,
- for disks also a **backed-up** SD card or a second card.

**For the MEGA65 over USB** (starting and debugging):

- a **JTAG adapter installed inside the MEGA65** (for example Trenz TE0790-03),
- a USB cable to the computer.

> **USB needs a JTAG adapter.** To connect over USB, a JTAG adapter must be installed inside the MEGA65 (for example Trenz TE0790-03). The same requirements apply as for the official mega65-tools. A MEGA65 has no such port ex works: the adapter is plugged onto the header JB1 on the mainboard, and the case has to be opened for that. **Ethernet does not need the adapter.**

**For the Ultimate 64 / Ultimate II+:**

- a device in the same network whose firmware offers the REST interface,
- its address and, if one is set, the network password.

## Overview

The **run target** of a system decides where **F5** sends your program: to the emulator or to a machine you have set up. The build itself is the same in both cases. So develop in the emulator first, and change only the run target for the test on the device.

| Device | Target system | Connection | Starting | Debugging |
|---|---|---|---|---|
| MEGA65 | MEGA65 | Ethernet and/or USB | yes | over USB only, with breakpoint and single step |
| Ultimate 64 / II+ | C64 | network | yes (`.prg`, `.crt`) | memory, pause, continue only |

VintageCoder does not access your devices when the user interface starts. A connection is made only when you test, start or debug.

> **Info:** The settings, including the network password, are kept in the file `settings.json` in your configuration folder.

## Create a machine

1. Open the settings (**⚙** or **Cmd/Ctrl+Comma**) and the page **Targets and hardware**.
2. Choose the system on the left (MEGA65 or C64).
3. Under **Real hardware**, click **Connect …** (“Connect MEGA65 (USB or Ethernet)” or “Connect Ultimate 64 / II+ (network)”). *Expected:* A new card for the machine.
4. Fill in the fields (see below) and click **Save** at the bottom. Until you save, everything is only a draft; **Discard** takes it back.
5. In the card **Start target**, choose the machine instead of “Emulator (default of the system)” and save. The quick way is the **Run target** field in the header.

![Settings, page for targets and hardware with the MEGA65 selected: the card of a connected machine with the field Connection set to Automatic (recommended), the switch Use Ethernet, the serial port and the button Test connection.](bild:einstellungen-mega65-hardware "The machine card of a real MEGA65.")

## The MEGA65

> **Info:** Connecting a real MEGA65 is **experimental**: not every path has been checked on the device, and a ROM or core update can break it. Checked on a MEGA65 R6 with core 0.97 and ROM 920413: starting over Ethernet, starting and debugging over USB (each from Windows and from a Mac), both together (from Windows) and the transfer of disks with a **second** SD card (from a Mac). Nothing has been confirmed on the device from Linux yet.

### What works over which connection?

| Task on a real MEGA65 | USB | Ethernet |
|---|---|---|
| Load and start a program (**F5**) | yes (large programs take noticeably long) | yes (turn on remote access with Shift + £ first) |
| Debugging (**F6**): breakpoint, registers, single step, memory | yes | no |
| Write watch (breakpoint of kind Write) | yes (slow, by single stepping) | no |
| Copy a disk to the SD card, mount it, start with the start disk | no (postponed) | yes (D81 only, start disk) |
| Test connection | yes (the monitor answers) | yes (listens whether the MEGA65 reports in) |
| You need | a **JTAG adapter inside the MEGA65** (for example Trenz TE0790-03), a USB cable and an entered serial port | core 0.96 or newer, DIP switch 2 on, `ETHLOAD.M65` on the SD card, MEGA65 and computer in the same network; **no JTAG adapter** |

**Both together:** Each connection works on its own. If you have set up both, starting and disks go over Ethernet and debugging goes over USB automatically.

### The fields of the machine

| Field | Meaning |
|---|---|
| Name, **Remove** | the name of the machine in the target selection, for example “MEGA65 (USB + Ethernet)” |
| **Connection** | **Automatic (recommended)**, **USB** or **Ethernet** |
| **Use Ethernet (starting and disks)** | with **Automatic** only |
| **Serial port** | the USB port; the list offers the ports found (examples: `COM3`, `/dev/ttyUSB0`, `/dev/cu.usbserial-…`) |
| **Baud rate (empty = 2000000)** | leave empty |
| **Network interface of the computer** | for example `en0` (macOS) or `eth0` (Linux), on Windows the number of the interface; often the field may stay empty |
| **Run RUN after the transfer** | off: the program is only loaded |

With **Automatic** the IDE picks the way per action: starting and disks over Ethernet if it is switched on, otherwise over USB; debugging over USB if a serial port is entered. Machines you created earlier keep their setting until you change or merge them (next paragraph). If the card mentions different connections per action from an earlier setting, **Remove them** clears them.

**Merge old separate entries:** if you still have one entry for your device fixed to **USB** and one fixed to **Ethernet**, the page **Targets and hardware** offers **Merge into one entry …** below the machines. VintageCoder cannot tell whether both are the same MEGA65; you decide. With several entries you choose the two, and where values differ (for example the name or the SD folder) which one applies. The confirmation also says what is dropped. Start targets naming one of the old entries, including those in projects, apply to the combined entry; where programs were started over USB so far, they now start over Ethernet. Nothing is stored until you choose **Save**.

### Prepare Ethernet on the device

1. Check that the core is **0.96 or newer**.
2. Set **DIP switch 2 to ON**. It sits inside the case on the mainboard (switch block S4) and is off ex works on many devices. Switch the MEGA65 off, unplug all cables, loosen the three bottom screws and push switch 2 towards the “ON” label.
3. Put `ETHLOAD.M65` into the root directory of the SD card if it is missing there (the file is part of the official SD card image).
4. Connect MEGA65 and computer to the network. A direct cable is safest; Wi-Fi and company networks often block the transfer (IPv6 link-local).
5. Switch the MEGA65 on and press **Shift + £**. *Expected:* The power light blinks green/yellow. Remote access lasts only until the next reset or power off.
6. Windows: Allow incoming UDP for VintageCoder in the firewall.

> **Caution:** Remote access is open to everyone in the same network, including the SD card. Do not switch it on in networks that are not yours.

### Prepare USB

1. The JTAG adapter is installed inside the MEGA65. Follow the documentation of the MEGA65 and of the mega65-tools when installing it.
2. Connect the adapter to the computer and switch the MEGA65 on.
3. In the card of the machine, choose the **Serial port** from the list. If none appears, usually the cable or the driver is missing.
4. Linux: Your user must be allowed to open the port (group `dialout` or `uucp`).
5. Close programs that hold the same port, for example M65Connect, `m65` or a terminal.

### Test the connection

1. For Ethernet: press **Shift + £** on the MEGA65.
2. Click **Test connection** in the card of the machine. *Expected:* With **Automatic**, all ways set up are tested and reported together, for example “USB: monitor answers · Ethernet: …: MEGA65 found on the network (…).”

The Ethernet test listens for up to five seconds whether the MEGA65 reports in; it sends nothing.

## Exercise: Hello on the MEGA65

You need the machine you set up as **run target** of the MEGA65.

### 1. Run the assembler example

1. On the start page, open the example `hello` for the MEGA65 (`examples/mega65/hello`).
2. Over Ethernet: press **Shift + £** on the MEGA65. Over USB: the MEGA65 is at `READY.`.
3. Press **F5**. *Expected:* The MEGA65 shows “hello mega65!” and two more lines, and the 256 colors run as stripes through the border. The program stays in an endless loop.
4. Press the **reset button** before you start again. Over Ethernet, press **Shift + £** again afterwards.

![Photo of a MEGA65 with its monitor: the screen runs the example examples/mega65/hello with three lines of text and colour bars at the top and bottom of the border, the computer's keyboard in front.](bild:mega65-hello-geraet "The example hello on a real MEGA65 (the photo shows the German version of the example).")

### 2. Run the BASIC example

1. Open the example `hello_basic` for the MEGA65.
2. Prepare the connection as above and press **F5**. *Expected:* “hello mega65!”, the border runs through the 16 colors.
3. Press a key. *Expected:* Border and background turn blue and “bye!” appears.

### 3. Stop with the debugger (USB only)

For this part you need the JTAG adapter and an entered serial port.

1. Open the example `hello` again and reset the MEGA65 to `READY.`.
2. In `hello.asm`, set a breakpoint on the line `lda #$00` directly after `mega65_enable_vic4` (click in the margin or **F9**).
3. Press **F6**. *Expected:* The Debug area names “MEGA65 (Hardware, USB)”, and the program stops at the breakpoint (on this line or the next one).
4. Step with **F10** instruction by instruction until `ldz #$00` is reached. In the section **Memory**, look at address `$0040` onwards. *Expected:* `00 00 01 00`, the 32-bit pointer to `$0001_0000` in the zero page.
5. Step on until behind `stq POINTER`. *Expected:* `01 00 01 00`, the pointer has been increased by one.
6. Press **Alt+F5** (Continue). *Expected:* The color stripes run.
7. End the session with **Shift+F5**. The breakpoint is removed and the MEGA65 keeps running.

On the real device **exactly one breakpoint** is possible. The hardware stops **before** the instruction.

## Disks on the MEGA65 (Ethernet only)

If your project has a disk and it is started over Ethernet, **F5** puts the **start disk** on the SD card, mounts it in drive 8, and then transfers and starts the program.

If a further disk of the project has **Insert when running: 9**, it goes along and is mounted in drive 9 (not checked on the device yet). If anything fails for drive 9, the program is not started and the message says so.

> **Caution:** Back up the SD card before your first attempt, best as a complete image (for example with Win32 Disk Imager or `dd`), or use a second card. Prepare a second card with the MEGA65 formatter and the official files, including `ETHLOAD.M65`. A card in the external microSD slot takes precedence over the internal one. The transfer has so far been checked with a second card only, never with a card in daily use.

### Exercise: The BASIC example from disk

1. On the start page, choose **Copy …** for the example `hello_basic` for the MEGA65, call the copy `hallo65` and open it.
2. In the main section **Project**, page **Output**, click the button for creating a D81 image in the card **Disks**.
3. Press **F7**. *Expected:* The **Output** tab shows a line for the disk `build/hallo65.d81` with `HELLO_BASIC`.
4. Reset the MEGA65, press **Shift + £** and then **F5**. *Expected:* The status bar shows “Copying the disk to the SD card: … %” (about 35 seconds for 1.6 MiB). Then the IDE reports `HALLO65.D81` on the card, mounted, program started, and the program runs.
5. After reset and **Shift + £**, start once more. *Expected:* “was already identical, nothing written”; the image is only mounted.

### Rules for the SD card

| Topic | Behaviour |
|---|---|
| Which disk | the **start disk** and the disk for **drive 9**; D81 (D64 not checked on the device) |
| Place | the top level of the card, or the **Folder on the SD card** from the settings |
| Name | in 8.3 format on the card. If the file name does not fit, a short name is made from the first four characters and four hex digits, the same on every run; the message names it |
| same file present | it is only mounted |
| different content present | the question “Replace the disk on the SD card?”; only **Replace** overwrites. Whatever was saved into the image on the MEGA65 is lost |
| `MEGA65.D81` | is never replaced |
| Protection | only the FAT32 partition is written; every sector is read back and compared |

If you do not want the question, turn on **Replace the disk on the SD card without asking** for the MEGA65 in the settings under **Targets and hardware**. Everything saved into that image on the MEGA65 is then gone at the next copy without warning.

**Folder on the SD card:** in the settings under **Targets and hardware** you can enter a folder for the MEGA65, for example `SPIELE/VC`. Disks are copied there and mounted from there. The folder must exist (create it on the PC or in the file manager of the MEGA65), each level needs an 8.3 name, at most six levels; hidden and system folders do not work. The folder has not been checked on the device yet. After the freezer a disk from a folder may be gone from the drive, because the MEGA65 then looks for it in the top level: start again with **F5**.

If you cancel the question, the MEGA65 is still waiting for data: press the reset button. Do not switch the MEGA65 off during the transfer.

If the disk cannot be transferred (wrong format, wrong length of the image, start over USB), only the program is transferred and the IDE names the reason. The disk editor has no button for copying to the MEGA65 yet.

## What happens at the start

| Case | Sequence |
|---|---|
| Ethernet, program from `$2001` | cold start, then `RUN`. For this the ROM copy in RAM is changed briefly; nothing is flashed. Afterwards remote access is off |
| Ethernet, other load address | jump to the address of the SYS line without initialising the machine again |
| USB, program from `$2001` | `RUN` is written into the keyboard buffer; the MEGA65 must be at `READY.` for that |
| USB, large program | the transfer runs in small blocks; a program of about 24 KiB takes noticeably long (estimated half a minute) |
| Debugging (**F6**) | over USB only, transfers the program only, never the disk |

If the MEGA65 is the run target and only Ethernet is set up, **F6** reports that debugging works over USB only. VintageCoder does not start the emulator instead.

## Ultimate 64 / Ultimate II+

> **Info:** The device tests of this connection ran with an Ultimate 64 II and firmware 3.14d.

### Set up

1. Under **Targets and hardware**, create the machine for the system C64 (**Connect Ultimate 64 / II+ (network)**).
2. Enter the **Address (192.168.1.50 or host:port)** of your device and, if set on the device, the **Network password (empty = none)**. **Show** displays it.
3. Decide with the switches **Reset the machine before the transfer** and **Run RUN after the transfer**.
4. Click **Test connection**. *Expected:* “connected: …” with product, firmware and host name.
5. Click **Save** and choose the machine as **Start target**.

![The machine card 'Ultimate 64' (Ultimate 64 / II+ (network)) with the address 192.168.1.50 as an example, a hidden network password with the button 'Show', the two switches and the buttons 'Test connection' and 'Remove'.](bild:einstellungen-ultimate "The machine card of an Ultimate.")

### Exercise: Hello on the Ultimate

1. Open the example `hello` for the C64 (`examples/c64/hello`).
2. Press **F5**. *Expected:* The greeting and the 16 colors with their names appear on the device; the IDE reports “… program started (… bytes)”.
3. Press the space bar on the device. *Expected:* The program returns to BASIC.

### What works

| Task | Behaviour |
|---|---|
| Starting (**F5**) | C64 programs only: `.prg` and modules `.crt`. A module always resets the device and starts |
| Disks | are not transferred |
| Debugging (**F6**) | sections **Memory**, **Watch** (without registers) and **Chips**, plus pause, continue and **Refresh** |
| Registers, stack, disassembly, breakpoints, snapshot | “Not available” |

Memory is read while the program is running, but not continuously: at the start, after your input and with **Refresh**. Reading `$D01E`, `$D01F`, `$DC0D` and `$DD0D` clears pending events on the device; the chip windows leave these registers out.

> **Info:** The debugger view for the Ultimate has not been checked on the device yet.

### Tests on the device

With the command line, mailbox tests also run on real hardware (see [Automatic testing](kapitel:tests)). The example `programmtest` comes with a test file for this. Work in a copy of the example, open a terminal in its folder and enter (with the address of your device):

```
vcc build
vcc test programmtest_postfach.vctest --backend u64:192.168.1.50
```

`vcc` asks before a run on hardware; `--yes` skips the question. The device is reset, loads the program and starts it.

On the **Ultimate 64** (not on the Ultimate II+), `programmtest_zyklen.vctest` can also measure cycles. For this the device must be set to “6510 Only” under *Data Streams ▸ Debug Stream Mode*. The second test of this file is deliberately too tight and therefore reports a hint.

## Common problems

### MEGA65 over Ethernet

| Message (beginning) | Remedy |
|---|---|
| “No MEGA65 found on the network” | press **Shift + £** (light blinking?), check DIP switch 2, cable, network, firewall |
| “The MEGA65 is not answering (after … tries …)” | switch remote access on again after every reset and power off, check the cable |
| “ETHLOAD.M65 on the MEGA65 is not answering” | is the file in the root directory of the SD card? **Shift + £** |
| “Network interface "…" not found” | enter the right interface or clear the field |
| “UDP port … is not available” | another program is already looking for the MEGA65; close it |
| “Sending to the MEGA65 failed” | check the network connection of the computer |
| “The MEGA65's acknowledgement does not match …” | try again; if another program runs on the device, reset it |

### MEGA65 over USB

| Message (beginning) | Remedy |
|---|---|
| “Serial port missing” | enter it in the card of the machine |
| “… serial port not found.” | MEGA65 on? Cable? Port name? JTAG adapter installed? |
| “… the serial port is busy.” | close M65Connect, `m65` or the terminal |
| “… no permission for the serial port” | Linux: group `dialout` or `uucp` |
| “… the MEGA65 monitor does not answer.” | right port? Switch the MEGA65 off and on again |
| “… unreadable reply” | leave the baud rate empty (2000000) |
| “Program loaded but not started: the MEGA65 did not read RUN.” | reset to `READY.` and start again |
| “Program loaded but not started: the CPU currently sees ROM at $….” | build the program from `$2001` with a BASIC stub, or start it on the MEGA65 itself |
| “… debugging works over USB only, not over Ethernet.” | enter the serial port (JTAG adapter needed) |

If the test over USB fails, the IDE also points to the JTAG adapter.

### SD card and disks

| Message (beginning) | Remedy |
|---|---|
| “… FAT 1 and FAT 2 differ” | repair the card on the PC (Windows `chkdsk /f`, macOS Disk Utility “First Aid”, Linux `fsck.vfat`). Nothing was written |
| ““…” is already on the SD card and has different content” | confirm with **Replace** or give the disk another name |
| “… but has a different size or is not contiguous” | delete or rename the file on the PC |
| “… belongs to the MEGA65 system” | give the disk another name |
| “There is no folder “…” on the SD card” | create the folder or correct **Folder on the SD card** (empty = top level) |
| “Only D81 images can be put on the MEGA65.” | set the format of the start disk to D81 |
| “… no contiguous free space” or “… no free entry” | make room on the PC |
| “The disk … is NOT transferred” | set the connection to Ethernet or fix the reason named |
| “… reads back differently from what was written” or “MEGA65 SD card: …” | press the reset button, check the card on the PC |

### Ultimate

| Message | Remedy |
|---|---|
| “Address missing” | enter the address in the card |
| “Ultimate 64 at …: …” or “no connection: …” | device on? Same network? Address right? |
| “The Ultimate network password is missing or wrong (403)” | enter the password as set on the device |
| “The Ultimate hardware only plays C64 programs” | use the run target of another system |
| “On the Ultimate you can only start .prg programs and .crt modules (no disk)” | choose a program or module as start program |

## What next?

- Set up disks: [Disks](kapitel:disketten)
- The debugger in detail: [The debugger](kapitel:debugger)
- Reference: [MEGA65 hardware](hilfe:mega65-hardware), [MEGA65](hilfe:mega65), [Settings](hilfe:settings), [Tests with vcc test](hilfe:tests)
