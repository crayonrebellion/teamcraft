"""Checks that the programs for Windows start at each address. The Dockerfile in the folder above uses this script.

Usage: check-program.py <program> [<program> ...]

Windows moves a program to a random address, and then changes each place in the program that has a mark.
A 64-bit program has marks only for addresses of 64 bits. An old linker with a new Rust can also put marks of 32 bits
on usual instructions. Windows then damages these instructions, and the program stops immediately when it starts.
Wine does not always move a program, so a test with Wine does not find this problem.
"""
import struct
import sys

UNUSED, ADDRESS_64 = 0, 10


def marks(data):
    """Counts the marks of each kind."""
    header = struct.unpack_from("<I", data, 60)[0]
    count, size = struct.unpack_from("<H", data, header + 6)[0], struct.unpack_from("<H", data, header + 20)[0]
    options = header + 24
    if struct.unpack_from("<H", data, options)[0] != 0x20B:
        raise SystemExit("This is not a 64-bit program.")
    sections = [struct.unpack_from("<IIII", data, options + size + 40 * i + 8) for i in range(count)]
    start, length = struct.unpack_from("<II", data, options + 112 + 8 * 5)
    place = next((raw + start - address for _, address, stored, raw in sections if address <= start < address + stored), None)
    if not start or place is None:
        raise SystemExit("The program has no marks, so Windows cannot move it.")
    kinds, end = {}, place + length
    while place < end:
        block = struct.unpack_from("<I", data, place + 4)[0]
        if block < 8:
            raise SystemExit("The list of the marks is damaged.")
        for (mark,) in struct.iter_unpack("<H", data[place + 8:place + block]):
            kinds[mark >> 12] = kinds.get(mark >> 12, 0) + 1
        place += block
    return kinds


for name in sys.argv[1:]:
    with open(name, "rb") as file:
        kinds = marks(file.read())
    wrong = sum(number for kind, number in kinds.items() if kind not in (UNUSED, ADDRESS_64))
    if wrong:
        raise SystemExit(f"{name}: {wrong} wrong marks. This program stops on Windows when it starts.")
    print(f"{name}: {kinds.get(ADDRESS_64, 0)} correct marks")
