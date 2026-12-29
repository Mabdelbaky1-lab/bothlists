"""Reads our Excel files with a reader of its own and says what is wrong with them.   /usr/bin/python3 -I excel.py FILE.xlsx ..."""
import re, sys, zipfile
from xml.etree import ElementTree as X
M = '{http://schemas.openxmlformats.org/spreadsheetml/2006/main}'; R = '{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id'
bad = 0
def wrong(file, what):
    global bad; bad += 1; print('BAD ', file.split('/')[-1], what)
for file in sys.argv[1:]:
    with zipfile.ZipFile(file) as z:
        if z.testzip(): wrong(file, 'a damaged part')
        part = {n: X.fromstring(z.read(n)) for n in z.namelist()}  # every part is well-formed XML, or this stops
    types = {e.get('PartName') for e in part['[Content_Types].xml'] if e.get('PartName')}
    if types != {'/' + n for n in part if n.startswith('xl/') and not n.endswith('.rels')}: wrong(file, 'parts and content types do not fit')
    targets = {e.get('Id'): 'xl/' + e.get('Target') for e in part['xl/_rels/workbook.xml.rels']}; styles = part['xl/styles.xml']
    formats = {e.get('numFmtId'): e.get('formatCode') for e in styles.iter(M + 'numFmt')}; looks = [formats.get(x.get('numFmtId'), x.get('numFmtId')) for x in styles.find(M + 'cellXfs')]
    for box in ('numFmts', 'fonts', 'fills', 'borders', 'cellXfs'):
        if int(styles.find(M + box).get('count')) != len(styles.find(M + box)): wrong(file, f'the number of {box}')
    sheets = part['xl/workbook.xml'].find(M + 'sheets'); names = [s.get('name') for s in sheets]; numbers = amounts = 0
    if len(set(n.lower() for n in names)) != len(names) or any(len(n) > 31 or re.search(r'[\\/?*\[\]:]', n) for n in names): wrong(file, f'names of sheets {names}')
    for s in sheets:
        root = part[targets[s.get(R)]]; order = [e.tag.replace(M, '') for e in root]
        if order != [t for t in ('sheetViews', 'cols', 'sheetData', 'autoFilter') if t in order]: wrong(file, f'order of the parts {order}')
        rows = [[(c.get('t', 'n'), int(c.get('s', 0)), ''.join(c.itertext())) for c in row] for row in root.find(M + 'sheetData')]
        if len({len(r) for r in rows}) != 1: wrong(file, f'{s.get("name")}: rows of different length')
        if root.findall(f'.//{M}f'): wrong(file, 'a formula')
        hidden = s.get('state') == 'hidden'
        if hidden != (rows[0][0][2] == 'bothlists 1'): wrong(file, f'{s.get("name")}: only the memory is hidden')
        for r, row in enumerate(rows):
            for c, (kind, look, text) in enumerate(row):
                if look >= len(looks): wrong(file, f'no such look: {look}')
                if kind == 'n' and text:
                    float(text); numbers += 1; amounts += looks[look].startswith('#,##0.00#')
                head = rows[0][c][2]
                if r and kind == 'n' and text and re.search(r'IBAN|Mobile|phone|No$|جوال', head): wrong(file, f'{head} is a number: {text}')
                if r and kind != 'n' and re.fullmatch(r'[\d.,-]+', text) and re.search(r'Salary|Amount|راتب|سكن|In list|في القائمة', head): wrong(file, f'{head} is a text: {text}')
                if text.count('\u2068') != text.count('\u2069'): wrong(file, f'a direction is not closed: {text}')
    print(f'{file.split("/")[-1]}: {len(names)} sheets, {numbers} numbers, {amounts} of them amounts')
sys.exit(1 if bad else 0)
