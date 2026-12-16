#!/usr/bin/env python3
"""Writes the small synthetic mzMLb files of crates/mzlab-lettori/tests/data/hdf5 with h5py (an HDF5 writer that is not ours), values invented by formula.
Usage: python3 tools/hdf5_fixtures.py [OUT_DIR]   (needs h5py and numpy; the files are committed, this script only regenerates them)."""
import sys
from pathlib import Path

import h5py
import numpy as np

OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent.parent / "crates/mzlab-lettori/tests/data/hdf5"


def mz(k, n):
    return 100.0 + 10.0 * k + 0.25 * np.arange(n)


def inten(k, n):
    return (1000.0 + k + np.arange(n)).astype("float32")


def xml(counts, ext_mz, ext_int, kind_mz="MS:1000523", kind_int="MS:1000521"):
    def arr(acc, name, kind, kname, ds, off, n, unit=""):
        return (
            f'<binaryDataArray encodedLength="0"><cvParam cvRef="MS" accession="{kind}" name="{kname}" value=""/>'
            f'<cvParam cvRef="MS" accession="MS:1000574" name="zlib compression" value=""/>'
            f'<cvParam cvRef="MS" accession="MS:1002841" name="external HDF5 dataset" value="{ds}"/>'
            f'<cvParam cvRef="MS" accession="MS:1002843" name="external array length" value="{n}"/>'
            f'<cvParam cvRef="MS" accession="MS:1002842" name="external offset" value="{off}"/>'
            f'<cvParam cvRef="MS" accession="{acc}" name="{name}" value=""/><binary/></binaryDataArray>'
        )

    spectra, off = [], 0
    for k, n in enumerate(counts):
        spectra.append(
            f'<spectrum index="{k}" id="scan={k + 1}" defaultArrayLength="{n}">'
            '<cvParam cvRef="MS" accession="MS:1000511" name="ms level" value="1"/>'
            '<cvParam cvRef="MS" accession="MS:1000127" name="centroid spectrum" value=""/>'
            '<cvParam cvRef="MS" accession="MS:1000130" name="positive scan" value=""/>'
            f'<scanList count="1"><cvParam cvRef="MS" accession="MS:1000795" name="no combination" value=""/><scan>'
            f'<cvParam cvRef="MS" accession="MS:1000016" name="scan start time" value="{0.5 * (k + 1)}" unitCvRef="UO" unitAccession="UO:0000031" unitName="minute"/>'
            '</scan></scanList>'
            f'<binaryDataArrayList count="2">{arr("MS:1000514", "m/z array", kind_mz, "64-bit float", ext_mz, off, n)}'
            f'{arr("MS:1000515", "intensity array", kind_int, "32-bit float", ext_int, off, n)}</binaryDataArrayList></spectrum>'
        )
        off += n
    tic = (
        '<chromatogram index="0" id="TIC" defaultArrayLength="6"><cvParam cvRef="MS" accession="MS:1000235" name="total ion current chromatogram" value=""/>'
        '<binaryDataArrayList count="2"><binaryDataArray encodedLength="0"><cvParam cvRef="MS" accession="MS:1000523" name="64-bit float" value=""/>'
        '<cvParam cvRef="MS" accession="MS:1002841" name="external HDF5 dataset" value="chromatogram_MS_1000595_double"/>'
        '<cvParam cvRef="MS" accession="MS:1002843" name="external array length" value="6"/><cvParam cvRef="MS" accession="MS:1002842" name="external offset" value="0"/>'
        '<cvParam cvRef="MS" accession="MS:1000595" name="time array" value="" unitCvRef="UO" unitAccession="UO:0000031" unitName="minute"/><binary/></binaryDataArray>'
        '<binaryDataArray encodedLength="0"><cvParam cvRef="MS" accession="MS:1000521" name="32-bit float" value=""/>'
        '<cvParam cvRef="MS" accession="MS:1002841" name="external HDF5 dataset" value="chromatogram_MS_1000515_float"/>'
        '<cvParam cvRef="MS" accession="MS:1002843" name="external array length" value="6"/><cvParam cvRef="MS" accession="MS:1002842" name="external offset" value="0"/>'
        '<cvParam cvRef="MS" accession="MS:1000515" name="intensity array" value="" unitCvRef="MS" unitAccession="MS:1000131" unitName="number of detector counts"/><binary/></binaryDataArray>'
        '</binaryDataArrayList></chromatogram>'
    )
    return (
        '<?xml version="1.0" encoding="utf-8"?>\n<mzML xmlns="http://psi.hupo.org/ms/mzml" id="synthetic" version="1.1.0">'
        '<cvList count="2"><cv id="MS" fullName="MS" version="4.1" URI="x"/><cv id="UO" fullName="UO" version="1" URI="x"/></cvList>'
        '<fileDescription><fileContent><cvParam cvRef="MS" accession="MS:1000579" name="MS1 spectrum" value=""/></fileContent></fileDescription>'
        '<softwareList count="1"><software id="s" version="1"><cvParam cvRef="MS" accession="MS:1000799" name="custom unreleased software tool" value="synthetic"/></software></softwareList>'
        '<instrumentConfigurationList count="1"><instrumentConfiguration id="IC"><cvParam cvRef="MS" accession="MS:1000031" name="instrument model" value=""/></instrumentConfiguration></instrumentConfigurationList>'
        '<dataProcessingList count="1"><dataProcessing id="dp"><processingMethod order="0" softwareRef="s"><cvParam cvRef="MS" accession="MS:1000544" name="Conversion to mzML" value=""/></processingMethod></dataProcessing></dataProcessingList>'
        f'<run id="run" defaultInstrumentConfigurationRef="IC"><spectrumList count="{len(counts)}" defaultDataProcessingRef="dp">'
        + "".join(spectra)
        + '</spectrumList><chromatogramList count="1" defaultDataProcessingRef="dp">'
        + tic
        + '</chromatogramList></run></mzML>'
    )


def write(path, counts, chunk=None, mz_type="<f8", big=False):
    n = sum(counts)
    allmz = np.concatenate([mz(k, c) for k, c in enumerate(counts)]).astype(mz_type)
    allint = np.concatenate([inten(k, c) for k, c in enumerate(counts)])
    text = np.frombuffer(xml(counts, "spectrum_MS_1000514_double", "spectrum_MS_1000515_float").encode(), dtype="int8")
    zip_opts = dict(compression="gzip", shuffle=True, fletcher32=True) if chunk else {}
    with h5py.File(path, "w") as f:
        f.create_dataset("mzML", data=text, chunks=(max(1, min(len(text), 4096)),) if chunk else None, compression="gzip" if chunk else None, fletcher32=bool(chunk))
        f["mzML"].attrs["version"] = np.bytes_("mzMLb 1.0")
        f.create_dataset("spectrum_MS_1000514_double", data=allmz, chunks=(chunk,) if chunk else None, **zip_opts)
        f.create_dataset("spectrum_MS_1000515_float", data=allint, chunks=(chunk,) if chunk else None, **zip_opts)
        f.create_dataset("chromatogram_MS_1000595_double", data=0.5 * np.arange(1, 7), chunks=(4,) if chunk else None, **zip_opts)
        f.create_dataset("chromatogram_MS_1000515_float", data=(100.0 * np.arange(1, 7)).astype("float32"), chunks=(4,) if chunk else None, **zip_opts)
    return n


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    write(OUT / "synth.mzMLb", [5, 3, 8], chunk=4)
    write(OUT / "synth_contiguous.mzMLb", [5, 3, 8])
    write(OUT / "synth_bigendian.mzMLb", [5, 3, 8], mz_type=">f8")
    write(OUT / "synth_many_chunks.mzMLb", [3000, 2, 5], chunk=8)
    with h5py.File(OUT / "not_mzmlb.h5", "w") as f:  # HDF5, but not an mzMLb file: no dataset `mzML`
        f.create_dataset("x", data=np.arange(4, dtype="int32"))
    for p in sorted(OUT.glob("*.mzMLb")):
        print(p.name, p.stat().st_size)
