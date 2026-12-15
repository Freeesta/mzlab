"""tools/crop_mzml.py: the RT window, the MS1 m/z clip (arrays and the numbers derived from them) and the MS2 precursor filter."""
import base64
import re
import struct
import sys
import zlib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import crop_mzml  # noqa: E402


def arr(kind, vals):
    name = "m/z array" if kind == "mz" else "intensity array"
    enc = base64.b64encode(zlib.compress(struct.pack(f"<{len(vals)}d", *vals))).decode()
    return (f'<binaryDataArray encodedLength="{len(enc)}"><cvParam name="64-bit float"/><cvParam name="zlib compression"/>'
            f'<cvParam name="{name}"/><binary>{enc}</binary></binaryDataArray>')


def spectrum(i, level, rt, mz, ints, prec=None, ref=None):
    sel = (f'<precursorList count="1"><precursor spectrumRef="{ref}"><selectedIonList><selectedIon>'
           f'<cvParam name="selected ion m/z" value="{prec}"/></selectedIon></selectedIonList></precursor></precursorList>') if prec else ""
    return (f'<spectrum index="{i}" id="scan={i}" defaultArrayLength="{len(mz)}"><cvParam name="ms level" value="{level}"/>'
            f'<cvParam name="base peak m/z" value="0"/><cvParam name="base peak intensity" value="0"/><cvParam name="total ion current" value="0"/>'
            f'<cvParam name="lowest observed m/z" value="0"/><cvParam name="highest observed m/z" value="0"/>'
            f'<scanList><scan><cvParam name="scan start time" value="{rt}" unitName="minute"/>'
            f'<scanWindowList><scanWindow><cvParam name="scan window lower limit" value="100.0"/><cvParam name="scan window upper limit" value="1000.0"/></scanWindow></scanWindowList>'
            f'</scan></scanList>{sel}<binaryDataArrayList count="2">{arr("mz", mz)}{arr("int", ints)}</binaryDataArrayList></spectrum>\n')


def doc():
    body = (spectrum(0, 1, 1.0, [150.0, 317.0, 500.0], [9.0, 5.0, 7.0])
            + spectrum(1, 2, 1.1, [60.0], [1.0], prec=317.0, ref="scan=0")
            + spectrum(2, 2, 1.2, [70.0], [1.0], prec=150.0, ref="scan=0")
            + spectrum(3, 1, 5.0, [317.0], [5.0]))
    return f'<mzML id="x"><run id="x"><spectrumList count="4">\n{body}</spectrumList></run></mzML>'


def test_clip_and_precursor_filter():
    out = crop_mzml.crop(doc(), 0.0, 2.0, "r", mz_range=(300.0, 400.0), precursors=[317.0])
    assert out.count("<spectrum ") == 2 and 'scan=3' not in out        # RT window; the MS2 of precursor 150 is dropped
    ms1 = re.search(r"<spectrum .*?</spectrum>", out, re.S).group(0)
    assert 'defaultArrayLength="1"' in ms1                               # only the peak at 317 stays
    assert 'name="base peak m/z" value="317.0"' in ms1 and 'name="total ion current" value="5.0"' in ms1
    assert 'name="lowest observed m/z" value="317.0"' in ms1 and 'value="300.0"' in ms1 and 'value="400.0"' in ms1
    kinds = [crop_mzml._decode(m.group(1)) for m in crop_mzml.ARRAY.finditer(ms1)]
    assert kinds[0][:2] == ("mz", [317.0]) and kinds[1][:2] == ("int", [5.0])


def test_plain_crop_keeps_everything_in_the_window():
    out = crop_mzml.crop(doc(), 0.0, 2.0, "r")
    assert out.count("<spectrum ") == 3 and 'defaultArrayLength="3"' in out


def test_sample_name_and_provenance_records_are_removed():
    head = ('<sampleList count="1"><sample id="_1" name="Real name"/></sampleList><run id="x">'
            '<userParam name="mzLab method/1" value="{&quot;file&quot;:&quot;real.qgd&quot;}"/>\n'
            '<userParam name="instrument model" value="Q1"/>\n<userParam name="mzLab conversion/1" value="{}"/>\n')
    out = crop_mzml.crop(f'<mzML id="x">{head}<spectrumList count="1">\n' + spectrum(0, 1, 1.0, [150.0], [9.0]) + "</spectrumList></run></mzML>", 0.0, 2.0, "neutral")
    assert 'name="neutral"' in out and "Real name" not in out and "real.qgd" not in out and "mzLab method/1" not in out and "mzLab conversion/1" not in out
    assert 'name="instrument model" value="Q1"' in out


def test_filter_string_keeps_only_that_scan_type():
    def scan(i, rt, flt):
        return spectrum(i, 1, rt, [100.0], [1.0]).replace('<scanList><scan>', f'<scanList><scan><cvParam name="filter string" value="{flt}"/>')
    text = '<mzML id="x"><run id="x"><spectrumList count="3">\n' + scan(0, 1.0, "EI scan") + scan(1, 1.1, "EI SIM") + scan(2, 1.2, "EI scan") + "</spectrumList></run></mzML>"
    out = crop_mzml.crop(text, 0.0, 2.0, "r", filter_string="EI scan")
    assert out.count("<spectrum ") == 2 and "EI SIM" not in out
    assert crop_mzml.crop(text, 0.0, 2.0, "r").count("<spectrum ") == 3


def test_provenance_records_with_other_attribute_order_or_a_type_are_removed():
    head = ('<sampleList count="1"><sample id="_1" name="Real name"/></sampleList><run id="x">'
            '<userParam name="mzLab method/1" type="xsd:string" value="{&quot;a&quot;:&quot;b&gt;c&quot;}"/>\n'
            '<userParam value="{}" name="mzLab conversion/1"/>\n<userParam name="keep" value="1"/>\n')
    out = crop_mzml.crop(f'<mzML id="x">{head}<spectrumList count="1">\n' + spectrum(0, 1, 1.0, [150.0], [9.0]) + "</spectrumList></run></mzML>", 0.0, 2.0, "n")
    assert "mzLab method/1" not in out and "mzLab conversion/1" not in out and 'name="keep"' in out


def test_filter_string_attribute_order_and_the_parent_of_an_ms2():
    def scan(i, rt, flt, level=1, ref=None):
        sp = spectrum(i, level, rt, [100.0], [1.0], prec=100.0 if ref else None, ref=ref)
        return sp.replace('<scanList><scan>', f'<scanList><scan><cvParam value="{flt}" name="filter string"/>')
    text = ('<mzML id="x"><run id="x"><spectrumList count="2">\n' + scan(0, 1.0, "EI SIM") + scan(1, 1.1, "EI scan", 2, "scan=0") + "</spectrumList></run></mzML>")
    out = crop_mzml.crop(text, 0.0, 2.0, "r", filter_string="EI scan")
    assert out.count("<spectrum ") == 1 and "EI SIM" not in out          # value before name still matches; the SIM parent is not put back
