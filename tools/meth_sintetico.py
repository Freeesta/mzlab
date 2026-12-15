"""A synthetic Thermo `.meth` (OLE2 container, one device `Dev` with one big stream `Text`) for parity tests; invented numbers, no laboratory data.
Same layout as the `meth()` builder of the mzlab-core meth tests, so the Rust tests and the parity test of the three surfaces read the same kind of file.
  python3 tools/meth_sintetico.py OUT.meth"""
import struct
import sys
from pathlib import Path

END, NONE = 0xFFFFFFFE, 0xFFFFFFFF
SIGNATURE = bytes([0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1])

# the Fusion "Method Summary" text with two scan events, one with stepped energies
FUSION = (
    "Orbitrap Fusion Method Summary\r\n\r\nGlobal Settings\r\n\tMethod Duration (min) = 30\r\n\tUse Lock Masses = Off\r\n\tStepped Energies = 20, 35, 60\r\n\r\n"
    "Experiment 1\r\n\tExperiment Name = MS\r\n\r\n\t\tScan MasterScan\r\n\t\t\tMSn Level = 1\r\n\t\t\tOrbitrap Resolution = 60K\r\n"
    "\t\t\tScan Range (m/z) = 150-800\r\n\t\t\tMaximum Injection Time (ms) = 100\r\n\t\t\tPolarity = Positive\r\n\r\n"
    "Scan Event 1\r\n\t\tScan ddMSnScan\r\n\t\t\tMSn Level = 2\r\n\t\t\tIsolation Window = Custom\r\n\t\t\tIsolation Window (m/z) = 1.5\r\n"
    "\t\t\tHCD Collision Energies (%) = 20, 35, 60\r\n\t\t\tOrbitrap Resolution = 22500\r\n"
)


def meth(text: str) -> bytes:
    """The container: header, one FAT sector, one directory sector, then the stream of `text` padded past the mini-stream cutoff."""
    body = bytearray(text.encode("latin-1"))
    body += b"\n" * (max(len(body), 4096) + 3 - len(body))
    sectors = -(-len(body) // 512)
    h = bytearray(512)
    h[:8] = SIGNATURE
    struct.pack_into("<H", h, 0x1E, 9)
    struct.pack_into("<H", h, 0x20, 6)
    struct.pack_into("<I", h, 0x2C, 1)
    struct.pack_into("<I", h, 0x30, 1)
    struct.pack_into("<I", h, 0x38, 0)
    struct.pack_into("<I", h, 0x3C, END)
    struct.pack_into("<I", h, 0x44, END)
    for i in range(109):
        struct.pack_into("<I", h, 0x4C + 4 * i, 0 if i == 0 else NONE)

    def entry(name, typ, child, start, size):
        e = bytearray(128)
        for i, c in enumerate(name):
            struct.pack_into("<H", e, 2 * i, ord(c))
        struct.pack_into("<H", e, 0x40, (len(name) + 1) * 2)
        e[0x42] = typ
        struct.pack_into("<I", e, 0x44, NONE)
        struct.pack_into("<I", e, 0x48, NONE)
        struct.pack_into("<I", e, 0x4C, child)
        struct.pack_into("<I", e, 0x74, start)
        struct.pack_into("<I", e, 0x78, size)
        return bytes(e)

    fat = [NONE] * 128
    fat[0], fat[1] = 0xFFFFFFFD, END
    for k in range(sectors):
        fat[2 + k] = END if k + 1 == sectors else 3 + k
    d = entry("Root Entry", 5, 1, END, 0) + entry("Dev", 1, 2, 0, 0) + entry("Text", 2, NONE, 2, len(body))
    d = d.ljust(512, b"\0")
    out = bytes(h) + struct.pack("<128I", *fat) + d + bytes(body)
    return out.ljust(512 * (3 + sectors), b"\0")


def write(path: Path) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(meth(FUSION))
    return path


if __name__ == "__main__":
    write(Path(sys.argv[1]))
