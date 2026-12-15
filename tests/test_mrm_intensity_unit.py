"""Intensity values and their XML units must come from the same mzML array."""
import base64
import struct

from mzlab.reader.mzml import Run


def array(accession, unit, values):
    data = base64.b64encode(struct.pack("<2d", *values)).decode()
    return (f'<binaryDataArray encodedLength="{len(data)}"><cvParam accession="MS:1000523"/>'
            f'<cvParam accession="{accession}" unitName="{unit}"/><binary>{data}</binary></binaryDataArray>')


def read(arrays, user=""):
    time = array("MS:1000595", "minute", [0, 1])
    xml = (f'<chromatogram index="0" id="SRM">{user}<binaryDataArrayList count="{len(arrays)+1}">'
           f'{time}{"".join(arrays)}</binaryDataArrayList></chromatogram>').encode()
    run = Run.__new__(Run)
    run._mm = xml
    run._chroms = [{"start": 0, "end": len(xml)}]
    return run.chromatogram(0)[1].tolist(), run.chromatogram_unit(0)


def test_mrm_intensity_unit_tracks_last_values():
    first = array("MS:1000515", "counts", [2, 3])
    last = array("MS:1000515", "ions &amp; counts", [4, 5])
    assert read([first, last]) == ([4, 5], "ions & counts")
    assert read([first, array("MS:1000515", "", [6, 7])]) == ([6, 7], "")
    assert read([array("MS:1000516", "charge", [8, 9]), first]) == ([2, 3], "counts")


def test_mrm_intensity_unit_decodes_once():
    assert read([array("MS:1000515", "&#xB5;A &amp;lt;", [1, 2])])[1] == "µA &lt;"
    fallback = '<userParam name="unit" value="ions &amp; counts"/>'
    assert read([array("MS:1000515", "number of detector counts", [2, 3])], fallback)[1] == "ions & counts"
