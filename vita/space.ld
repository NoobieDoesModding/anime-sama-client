/* vita-elf-create appends module metadata to the executable segment. */
SECTIONS { . = . + 0x4000; }
INSERT AFTER .eh_frame;
