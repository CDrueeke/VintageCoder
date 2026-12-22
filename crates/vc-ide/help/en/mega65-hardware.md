# MEGA65 on the device (USB and Ethernet)

> **Experimental.** Running over Ethernet has been checked on a MEGA65 R6 (core 0.97, ROM 920413), from Windows and from a Mac. Transferring disks to the SD card over Ethernet has been checked with a **second card** (copy, compare, mount, replace, F5 with a start disk, from a Mac); nobody has tried it with the card you use every day. Over USB, loading, running and debugging from the IDE have been checked on the device, from Windows and from a Mac. Both connections together have been checked from Windows.

## Two connections
A machine of the type MEGA65 (Settings > **Targets and hardware** > MEGA65 > **Real hardware**, button **Connect MEGA65**) is entered there. There is **one entry per MEGA65**; in the target list it shows the ways that are set up, for example "MEGA65 (USB + Ethernet)". The field **Connection** is set to **Automatic (recommended)**: you enter the **serial port** (USB) and/or switch on **Use Ethernet**, and the IDE picks the best way per action: starting and disks over Ethernet (if switched on), debugging over USB (if entered). The table shows what each way can do. If you want to fix it, choose **USB** or **Ethernet**.

![Settings, page for targets and hardware with the MEGA65 selected: the card of a connected machine with the field Connection set to Automatic (recommended), the switch Use Ethernet, the serial port and the button Test connection.](bild:einstellungen-mega65-hardware "The machine card of a real MEGA65.")

> **USB needs a JTAG adapter.** To connect over USB, a JTAG adapter must be installed inside the MEGA65 (for example Trenz TE0790-03). The same requirements apply as for the official mega65-tools.

| Task on a real MEGA65 | USB | Ethernet |
|---|---|---|
| Load and start a program (F5) | yes (own monitor; large programs take noticeably long) | yes (without the 16-byte blocks of the USB monitor; switch on remote access first with Shift + £) |
| Debug (F6): breakpoint, registers, single step, memory | yes | no |
| Write watch (breakpoint of the kind Write) | yes (slow, by single-stepping) | no |
| Copy a disk to the SD card, mount it, start with the start disk | no (postponed) | yes (D81 and D64, start disk) |
| Test the connection | yes (the monitor answers) | yes (listens whether the MEGA65 reports) |
| You need | a JTAG adapter inside the MEGA65 (for example Trenz TE0790-03), a USB cable and an entered serial port | core 0.96 or newer, DIP switch 2 on, `ETHLOAD.M65` on the SD card, MEGA65 and computer in the same network |

**Both together:** With **Automatic** (or with **Ethernet** and a serial port entered), starting and disks go over Ethernet and debugging goes over USB by itself. Each connection also works alone; without USB, F6 reports that debugging works only over USB. Details: help "MEGA65 on hardware".

**Merge old separate entries:** if you still have one entry for your device fixed to **USB** and one fixed to **Ethernet**, the page **Targets and hardware** offers **Merge into one entry …** below the machines. VintageCoder cannot tell whether both are the same MEGA65; you decide. With several entries you choose the two, and where values differ (for example the name or the SD folder) which one applies. The confirmation also says what is dropped. Start targets naming one of the old entries, including those in projects, apply to the combined entry; where programs were started over USB so far, they now start over Ethernet. Nothing is stored until you choose **Save**.

**A program is still running (USB):** a program from `$2001` is started by BASIC with `RUN`. If a program is still running on the MEGA65, nothing reads the command: F5 and F6 then report “Program loaded but not started”. Reset the MEGA65 to `READY.` and start again.

**Large programs (USB):** the monitor accepts only short input lines, so the IDE writes the program in blocks of 16 bytes and waits for an answer after each one. A program of about 24 KiB takes noticeably long over USB (estimated half a minute). Over Ethernet there are no such 16-byte blocks; there is no timing measurement for it yet.

VintageCoder does the transfer itself; you need no additional programs for it.

## Setting up Ethernet (on the device)
1. Core **0.96 or newer**.
2. **DIP switch 2 to ON.** It sits inside the case on the mainboard (switch block S4); on many devices it is off from the factory. Power off, unplug all cables, remove the three lower screws and slide switch 2 towards the lettering "ON".
3. The file `ETHLOAD.M65` is in the root directory of the SD card (part of the official SD card image).
4. **Turn on remote access with Shift + £** (the power LED blinks green/yellow). This lasts only until the next reset or power off.
5. PC and MEGA65 in the same network (IPv6 link-local). Wi-Fi and company networks often block this.
6. In the field **Network interface of the computer**, enter the interface of the PC (macOS for example `en0`, Linux `eth0`, Windows the index) or leave it empty.
7. Windows: the firewall must allow incoming UDP for VintageCoder.

**Security:** Remote access is open to everyone in the same network (control and SD card). Do not turn it on in networks you do not trust.

## Running a program
F5 with the machine as run target. The IDE looks for the MEGA65, transfers the program into memory and starts it:
- **Programs from `$2001`** (BASIC, and machine programs with a SYS line): the MEGA65 does a cold start and executes `RUN`. Without the switch **Run RUN after the transfer** it only loads. For this the transfer briefly changes the ROM copy in memory; nothing is flashed.
- **Other load addresses:** the IDE jumps to the address of the SYS line without initialising the computer again.

After a start remote access is off; press Shift + £ again before the next F5. If the device does not answer, the message names the possible causes.

## Disk to the SD card, mount, run
**Checked on the device with a second card. Back up the SD card before the first try** (best as a whole image), or use a second card. Copying one disk (1.6 MiB) takes about 35 seconds; the status bar shows the progress.

- **F5** for a project with a disk: the **start disk** (first disk, **D81** or **D64**) goes to the card and is mounted, then the built program is transferred and started. This applies only if Ethernet is used (**Automatic** with Ethernet switched on, or the connection **Ethernet**); over **USB** only the program is transferred, with a note. If something does not fit (another format, wrong length of the image), again only the program is transferred and the reason is named. The disk with **Insert when running: 9** goes along as well (next point), other further disks do not. The disk editor has no copy button yet.
- **Second disk in drive 9** (**not checked on the device yet**): if a further disk of the project has **Insert when running: 9** (D81 or D64), F5 copies it to the card as well and mounts it in drive 9. For drive 10 or 11 the output names the reason and only the start disk goes along. If both images would get the same name on the card, the second one does not go along. Replacing, `MEGA65.D81` and the question apply to each file; you are asked before anything is written. If copying or mounting for drive 9 fails, the program is **not started** and the message says so. If the MEGA65 reports an image as already mounted (for example after swapping the two disks), press the reset button.
- **D64** (35 tracks, 174848 bytes) has **not been checked on the device yet**. The MEGA65 only accepts it from an SD card with 2 or 4 KB clusters; otherwise nothing is written and the transfer stops with that reason (the program is not transferred either).
- **Location:** the **top level** of the card, or the folder entered for the MEGA65 as **Folder on the SD card** under Settings ▸ **Targets and hardware** (empty = top level). The name of a disk on the card must have the 8.3 format: if the file name does not fit (more than eight characters, spaces, umlauts), a short name is made from the first four characters and four hex digits, the same on every run. The message names it together with the folder.
- **Folder on the SD card** (**not checked on the device yet**): the folder must **exist**; VintageCoder does not create folders. Create it on the PC or in the file manager of the MEGA65. Each level needs an 8.3 name (at most eight characters, plus a dot and at most three for an extension), levels are separated by `/`, for example `SPIELE/VC`, at most six levels. The MEGA65 does not find hidden or system folders; folders with a differing long name are refused. If the folder is missing or a name does not fit, nothing is written and the message says why. Disks are copied to and mounted from this folder, for drives 8 and 9, over Ethernet and USB. The question before replacing is asked again for each folder.
- **Folder and freezer:** after the freezer the MEGA65 (according to the source of its hypervisor, not checked on the device) looks up a mounted disk by its name in the top level. A disk from a folder may then be gone from the drive, or a file of the same name from the top level is in it. Start again with F5.
- **Replacing:** if a file with the same name and the same content is already there, nothing is written, it is only mounted. If its content differs, it is **never replaced without confirmation**: replacing discards whatever was saved into the image on the MEGA65. If the file has a different size or is not contiguous, the transfer aborts. `MEGA65.D81` is never replaced.
- **Replace without asking:** under Settings ▸ **Targets and hardware** every MEGA65 has the switch **Replace the disk on the SD card without asking** (default: off). When on, VintageCoder replaces a disk of the same name right away. Everything saved into that image on the MEGA65 (high scores, your own files) is gone. `MEGA65.D81` is still never replaced.
- **Safeguards:** only the FAT32 partition is written (allocation table, directory, free space), never the partition table or the system partition. Every sector is read back and compared; any difference aborts.
- Do not switch off the MEGA65 during the transfer. After an abort press the reset button.
- **After an abort** the file allocation of the card can be inconsistent. If the IDE reports that FAT 1 and FAT 2 differ, it writes nothing any more: put the card into your computer and have it repaired (Windows `chkdsk /f`, macOS Disk Utility “First Aid”, Linux `fsck.vfat`).

## Testing the connection
The button **Test connection** of the machine checks the chosen connection. USB checks whether the monitor answers. Ethernet listens whether the MEGA65 announces itself on the network (sends nothing).

## Still open
Transferring disks has been checked with a second card, not with a card in daily use. Starting over Ethernet from Linux has not been confirmed yet.
