/* Holtek HT32F52352 memory map preserving the 15 KB IAP bootloader (0x0000..0x3BFF) */
/* and the trailing 1 KB config page (0x1FC00..0x1FFFF).                                */
MEMORY
{
  FLASH : ORIGIN = 0x00003C00, LENGTH = 112K
  RAM   : ORIGIN = 0x20000000, LENGTH = 16K
}
