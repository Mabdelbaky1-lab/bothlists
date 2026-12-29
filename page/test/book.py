"""Reads an Excel file with nothing but Python and says what stands in it, as JSON.   python3 -I book.py FILE.xlsx
It is strict on purpose: a file that Excel would have to repair must fail here."""
import json, re, sys, zipfile
import xml.etree.ElementTree as X
M = '{http://schemas.openxmlformats.org/spreadsheetml/2006/main}'; R = '{http://schemas.openxmlformats.org/officeDocument/2006/relationships}'; P = '{http://schemas.openxmlformats.org/package/2006/relationships}'
z = zipfile.ZipFile(sys.argv[1]); assert z.testzip() is None, 'a part has a wrong checksum'
names = z.namelist(); assert len(names) == len(set(names)), 'a part stands twice'
parts = {n: X.fromstring(z.read(n)) for n in names}  # fails if one is not well-formed
T = '{http://schemas.openxmlformats.org/package/2006/content-types}'
for o in parts['[Content_Types].xml'].iter(T + 'Override'): assert o.get('PartName')[1:] in parts, 'content type for a missing part ' + o.get('PartName')
rel = {r.get('Id'): r.get('Target') for r in parts['xl/_rels/workbook.xml.rels'].iter(P + 'Relationship')}
for t in rel.values(): assert 'xl/' + t in parts, 'missing part ' + t
book = parts['xl/workbook.xml']; styles = len(parts['xl/styles.xml'].find(M + 'cellXfs')); out = []
def column(ref):
    n = 0
    for c in re.match('[A-Z]+', ref).group(): n = n * 26 + ord(c) - 64
    return n - 1
for s in book.find(M + 'sheets'):
    name = s.get('name'); assert 0 < len(name) <= 31 and not re.search(r'[\\/?*\[\]:]', name) and name.strip("'") == name, 'sheet name ' + repr(name)
    sheet = parts['xl/' + rel[s.get(R + 'id')]]; rows = []; order = [c.tag.replace(M, '') for c in sheet]
    right = ['sheetPr', 'dimension', 'sheetViews', 'sheetFormatPr', 'cols', 'sheetData', 'sheetProtection', 'autoFilter', 'mergeCells', 'conditionalFormatting', 'dataValidations', 'hyperlinks', 'pageMargins', 'pageSetup', 'headerFooter']
    assert [right.index(t) for t in order] == sorted(right.index(t) for t in order), f'{name}: parts in a wrong order {order}'
    last = 0; formulas = 0
    for row in sheet.find(M + 'sheetData'):
        r = int(row.get('r') or last + 1); assert r > last, f'{name}: row {r} after {last}'; last = r
        while len(rows) < r - 1: rows.append([])
        cells = []
        for c in row:
            assert int(c.get('s') or 0) < styles, f'{name}: unknown style'
            if c.get('r'):
                at = column(c.get('r')); assert at >= len(cells), f'{name}: cells in a wrong order'
                cells += [''] * (at - len(cells))
            formulas += c.find(M + 'f') is not None; kind = c.get('t') or 'n'; v = c.find(M + 'v')
            if kind == 'inlineStr': cells.append(''.join(t.text or '' for t in c.iter(M + 't')))
            elif v is None: cells.append('')
            else: assert kind == 'n', f'{name}: cell of kind {kind}'; n = float(v.text); cells.append(int(n) if n == int(n) else n)
        assert all(len(c) <= 32767 for c in cells if isinstance(c, str)), f'{name}: a cell is too long'
        rows.append(cells)
    f = sheet.find(M + 'autoFilter'); v = next(iter(sheet.iter(M + 'sheetView')), None)
    out.append({'name': name, 'hidden': s.get('state') in ('hidden', 'veryHidden'), 'rows': rows, 'formulas': formulas, 'filter': f is not None and f.get('ref'), 'rtl': v is not None and v.get('rightToLeft') == '1'})
assert len({s['name'].lower() for s in out}) == len(out), 'two sheets have one name'; assert not out[0]['hidden'], 'the first sheet is hidden'
print(json.dumps({'sheets': out, 'connections': any('external' in n.lower() or 'connection' in n.lower() for n in names)}, ensure_ascii=False))
