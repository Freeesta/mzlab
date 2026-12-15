"""Intensity values and their XML units must come from the same mzML array."""
import base64
import struct

from mzlab.reader.mzml import Run


def array(accession, unit, values):
    data = base64.b64encode(struct.pack("<2d", *values)).decode()
    return (f'<binaryDataArray encodedLength="{len(data)}"><cvParam accession="MS:1000523"/>'
            f'<cvParam accession="{accession}" unitName="{unit}"/><binary>{data}</binary></binaryDataArray>')


def read(arrays, user="", *, time=None, with_time=False):
    time = time or array("MS:1000595", "minute", [0, 1])
    xml = (f'<chromatogram index="0" id="SRM">{user}<binaryDataArrayList count="{len(arrays)+1}">'
           f'{time}{"".join(arrays)}</binaryDataArrayList></chromatogram>').encode()
    run = Run.__new__(Run)
    run._mm = xml
    run._chroms = [{"start": 0, "end": len(xml)}]
    t, y = run.chromatogram(0)
    return (t.tolist(), y.tolist(), run.chromatogram_unit(0)) if with_time else (y.tolist(), run.chromatogram_unit(0))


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


def test_mrm_intensity_unit_paired_tags():
    time = array("MS:1000595", "minute", [0, 2]).replace("/>", "></cvParam>")
    user = '<userParam name="unit" value="counts"></userParam>'
    assert read([array("MS:1000515", "", [2, 3])], user, time=time) == ([2, 3], "counts")


def test_mrm_intensity_unit_selected_time_scale():
    seconds = array("MS:1000595", "second", [0, 120]).replace(
        'unitName="second"', 'name="time array" value="" unitCvRef="UO" unitAccession="UO:0000010"')
    minutes = array("MS:1000595", "minute", [0, 5])
    signal = array("MS:1000515", "counts", [1, 2])
    assert read([minutes, signal], time=seconds, with_time=True)[0] == [0, 5]
    assert read([seconds, signal], with_time=True)[0] == [0, 2]
    for unit, end in (("second", 60), ("millisecond", 60000), ("hour", 1 / 60)):
        assert read([array("MS:1000595", unit, [0, end]), signal], with_time=True)[0] == [0, 1]


def test_mrm_intensity_unit_first_primary():
    signal = array("MS:1000515", "counts", [2, 3])
    mobility = array("MS:1002476", "ms", [4, 5])
    assert read([signal, mobility.replace("<binary>", '<cvParam accession="MS:1000515"/><binary>')]) == ([2, 3], "counts")
    assert read([signal.replace("<binary>", '<cvParam accession="MS:1002476"/><binary>')]) == ([2, 3], "counts")


def test_mrm_intensity_unit_first_fallback():
    temperature = array("MS:1000786", "degree Celsius", [25, 30])
    other = array("MS:1000516", "charge", [1, 2])
    assert read([temperature, other]) == ([25, 30], "degree Celsius")
    assert read([array("MS:1000786", "", [4, 5]), other]) == ([4, 5], "")
