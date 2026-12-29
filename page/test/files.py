"""Makes test files with invented names.   /usr/bin/python3 -I files.py FOLDER"""
import os, sys, zipfile
d = sys.argv[1]; os.makedirs(d, exist_ok=True)
def put(n, b): open(os.path.join(d, n), 'wb').write(b)
def xlsx(name, sheets, shared=True):
    esc = lambda t: str(t).replace('&', '&amp;').replace('<', '&lt;'); col = lambda c: chr(65 + c); texts = []
    with zipfile.ZipFile(os.path.join(d, name), 'w', zipfile.ZIP_DEFLATED) as z:
        z.writestr('[Content_Types].xml', '<Types/>')
        z.writestr('xl/workbook.xml', '<workbook xmlns:r="r"><bookViews><workbookView activeTab="0"/></bookViews><sheets>' + ''.join(f'<sheet name="{n}" sheetId="{i+1}" r:id="r{i+1}"/>' for i, (n, *_ ) in enumerate(sheets)) + '</sheets></workbook>')
        z.writestr('xl/_rels/workbook.xml.rels', '<Relationships>' + ''.join(f'<Relationship Id="r{i+1}" Target="worksheets/sheet{i+1}.xml"/>' for i in range(len(sheets))) + '</Relationships>')
        z.writestr('xl/styles.xml', '<styleSheet><numFmts><numFmt numFmtId="170" formatCode="00000000000"/></numFmts><cellXfs><xf numFmtId="0"/><xf numFmtId="14"/><xf numFmtId="170"/></cellXfs></styleSheet>')
        for i, (n, rows, hidden) in enumerate(sheets):
            o = []
            for r, row in enumerate(rows):
                o.append(f'<row r="{r+1}"' + (' hidden="1"' if r + 1 in hidden else '') + '>')
                for c, v in enumerate(row):
                    if v is None or v == '': continue
                    if isinstance(v, tuple): o.append(f'<c r="{col(c)}{r+1}" s="{v[1]}"><v>{v[0]}</v></c>')
                    elif isinstance(v, int): o.append(f'<c r="{col(c)}{r+1}"><v>{v}</v></c>')
                    else: texts.append(v); o.append(f'<c r="{col(c)}{r+1}" t="s"><v>{len(texts)-1}</v></c>')
                o.append('</row>')
            z.writestr(f'xl/worksheets/sheet{i+1}.xml', '<worksheet><sheetData>' + ''.join(o) + '</sheetData></worksheet>')
        z.writestr('xl/sharedStrings.xml', '<sst>' + ''.join(f'<si><t>{esc(t)}</t></si>' for t in texts) + '</sst>')
# title lines above, a hidden row, numbers with a format, dates, a second sheet
xlsx('staff.xlsx', [('الموظفون', [['كشف الموظفين - ديسمبر'], [], ['رقم الموظف', 'اسم الموظف', 'تاريخ الميلاد', 'رقم الجوال', 'ملاحظات'],
    [1041, 'ناصر عمر الراوي', (32875, 1), (7700900141, 2), '=1+1'], [1042, 'هدى سامي النجار', (33000, 1), (7700900142, 2), '<b>x</b>'], [1043, 'ماجد وليد العنزي', (33111, 1), '', ''],
    [1044, 'صف مخفي قديم', '', '', ''], [1045, '<img src=x onerror=alert(1)> سالم فهد العتيبي', '', '', '']], [7]), ('قديم', [['x', 'y']], [])])
put('bank.csv', '\ufeffAccount holder name,Account number,Mobile,Birth date\r\n"AL-RAWI, NASSER OMAR",7001,+44 7700 900141,02/01/1990\r\nHuda S. Alnajjar,7002,07700900142,\r\nMajed Al-Enazi,7003,,\r\nTariq Shaheen,7004,,\r\n'.encode('utf-8'))
put('old-arabic.csv', 'الاسم;المدينة\r\nناصر عمر الراوي;الرياض\r\nهدى سامي النجار;جدة\r\nماجد وليد العنزي;حائل\r\n'.encode('windows-1256'))
put('names-only.txt', 'ناصر عمر الراوي\nهدى سامي النجار\nماجد وليد العنزي\n'.encode('utf-8'))
put('wrong.pdf', b'%PDF-1.7 nothing'); put('wrong.png', b'\x89PNG\r\n\x1a\n0000'); put('old.xls', b'\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1' + b'\0' * 600)
put('locked.xlsx', b'\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1' + 'EncryptedPackage'.encode('utf-16le')); put('empty.csv', b''); put('blank.csv', b'\r\n,,\r\n'); put('page.xls', b'<html><table><tr><td>x')
put('broken.xlsx', b'PK\x03\x04' + b'\1' * 400)
with zipfile.ZipFile(os.path.join(d, 'letter.docx'), 'w') as z: z.writestr('word/document.xml', '<w/>')
put('binary.dat', bytes(range(256)) * 40); put('long.csv', ('Name\n' + ''.join(f'Nasser Omar {i}\n' for i in range(20500))).encode())
put('just-headings.csv', b'Name,City\n')

# ---- Files as offices really have them, and beside each one what has to come out of it (office.mjs reads expect.json).
import io, json
office = os.path.join(d, 'office'); os.makedirs(office, exist_ok=True); expect = {}
P = [('Nasser Omar Al-Rawi', 'ناصر عمر الراوي'), ('Huda Sami Al-Najjar', 'هدى سامي النجار'), ('Majed Waleed Al-Enazi', 'ماجد وليد العنزي'), ('Salma Adel Al-Harthi', 'سلمى عادل الحارثي'),
     ('Tariq Fahd Shaheen', 'طارق فهد شاهين'), ('Reem Khaled Al-Dosari', 'ريم خالد الدوسري'), ('Yasser Hassan Attia', 'ياسر حسن عطية'), ('Lina Bader Al-Qahtani', 'لينا بدر القحطاني')]
EN, AR = [p[0] for p in P], [p[1] for p in P]
east = lambda t: str(t).translate(str.maketrans('0123456789,.', '٠١٢٣٤٥٦٧٨٩٬٫'))
iban = lambda n: f'SA00{7000000000000000 + n:020d}'          # check digits 00 are never right, so nobody owns it
fours = lambda t: ' '.join(t[i:i + 4] for i in range(0, len(t), 4))
phone = lambda n: f'+44 7700 900{n:03d}'                      # kept free for films and books

FORMATS = ['General', 'yyyy-mm-dd', '0000000000', '#,##0.00', '_-* #,##0.00\\ [$ر.س.-401]_-;-* #,##0.00\\ [$ر.س.-401]_-', '000\\ 000\\ 0000', 'dd/mm/yyyy', 'h:mm', '"EMP-"0000', '#,##0;[Red](#,##0)']
class N(tuple): pass                                          # a number with a format: N((5500, 3))
def num(value, form=0): return N((value, form))
def excel(name, sheets, x='', quote='"', place='xl/', inline=False, start1904=False, absolute=False, **want):
    """sheets: [(name, rows, {'merge': [...], 'hide': {row, ...}, 'state': 'hidden'})]. x: a prefix for every tag, as some programs write it."""
    def col(c): return (chr(64 + c // 26) if c > 25 else '') + chr(65 + c % 26)
    esc = lambda t: str(t).replace('&', '&amp;').replace('<', '&lt;').replace('"', '&quot;').replace("'", '&apos;'); texts = []; t = lambda s: s.replace('</', '</' + x).replace('<', '<' + x).replace('<' + x + '/' + x, '</' + x).replace('"', quote)
    with zipfile.ZipFile(os.path.join(office, name), 'w', zipfile.ZIP_DEFLATED) as z:
        O = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships'; ns = f'xmlns{":" + x[:-1] if x else ""}="http://schemas.openxmlformats.org/spreadsheetml/2006/main"'
        z.writestr('[Content_Types].xml', '<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/></Types>')
        z.writestr('_rels/.rels', f'<Relationships><Relationship Id="rId1" Type="{O}/officeDocument" Target="{place}workbook.xml"/></Relationships>')
        z.writestr(place + 'workbook.xml', t(f'<workbook {ns} xmlns:r="{O}">' + ('<workbookPr date1904="1"/>' if start1904 else '') + '<bookViews><workbookView activeTab="0"/></bookViews><sheets>' + ''.join(f'<sheet name="{esc(n)}" sheetId="{i+1}"' + (f' state="{o["state"]}"' if 'state' in o else '') + f' r:id="r{i+1}"/>' for i, (n, _, o) in enumerate(sheets)) + '</sheets></workbook>'))
        z.writestr(place + '_rels/workbook.xml.rels', '<Relationships>' + ''.join(f'<Relationship Id="r{i+1}" Target="{"/" + place if absolute else ""}worksheets/sheet{i+1}.xml"/>' for i in range(len(sheets))) + '</Relationships>')
        z.writestr(place + 'styles.xml', t(f'<styleSheet {ns}><numFmts>' + ''.join(f'<numFmt numFmtId="{170+i}" formatCode="{esc(f)}"/>' for i, f in enumerate(FORMATS)) + '</numFmts><cellXfs>' + ''.join(f'<xf numFmtId="{170+i if i else 0}"/>' for i in range(len(FORMATS))) + '</cellXfs></styleSheet>'))
        for i, (n, rows, o) in enumerate(sheets):
            out = []
            for r, row in enumerate(rows):
                out.append(f'<row r="{r+1}"' + (' hidden="1"' if r + 1 in o.get('hide', ()) else '') + '>')
                for c, v in enumerate(row):
                    at = f'r="{col(c)}{r+1}"'
                    if v is None or v == '': continue
                    if isinstance(v, N): out.append(f'<c {at} s="{v[1]}"><v>{v[0]}</v></c>')
                    elif isinstance(v, (int, float)): out.append(f'<c {at}><v>{v}</v></c>')
                    elif isinstance(v, dict): out.append(f'<c {at} t="{v["t"]}"><f>{esc(v.get("f", "A1"))}</f><v>{esc(v["v"])}</v></c>')
                    elif inline: out.append(f'<c {at} t="inlineStr"><is><t>{esc(v)}</t></is></c>')
                    else: texts.append(v); out.append(f'<c {at} t="s"><v>{len(texts)-1}</v></c>')
                out.append('</row>')
            merge = o.get('merge', [])
            z.writestr(f'{place}worksheets/sheet{i+1}.xml', t(f'<worksheet {ns}><sheetData>' + ''.join(out) + '</sheetData>' + ('<mergeCells>' + ''.join(f'<mergeCell ref="{m}"/>' for m in merge) + '</mergeCells>' if merge else '') + '</worksheet>'))
        z.writestr(place + ('SharedStrings.xml' if absolute else 'sharedStrings.xml'), t(f'<sst {ns}>' + ''.join(f'<si><t>{esc(s)}</t></si>' for s in texts) + '</sst>'))
    expect[name] = want
def text(name, lines, code='utf-8', sign=',', end='\r\n', **want):
    q = lambda v: '"' + str(v).replace('"', '""') + '"' if any(s in str(v) for s in (sign, '"', '\n')) else str(v)
    with open(os.path.join(office, name), 'wb') as f: f.write((lines if isinstance(lines, str) else end.join(sign.join(q(v) for v in line) for line in lines) + end).encode(code))
    expect[name] = want
def bad(name, data, sentence):
    with open(os.path.join(office, name), 'wb') as f: f.write(data)
    expect[name] = {'error': sentence}
pay = [5000, 6200, 4800.5, 7100, 5300, 6900, 4500, 8000]; days = [32875, 33000, 33111, 31500, 30222, 34010, 32001, 33333]  # 1990-01-02 …

# 1 to 4: payroll
excel('payroll-merged.xlsx', [('Payroll', [['Palm Shade Trading Est. - Payroll, December 2026'], [], ['Employee', '', '', 'Salary', '', '', '', 'Bank'], ['No', 'Name', 'Nationality', 'Basic', 'Housing', 'Transport', 'Net', 'IBAN']]
    + [[1001 + i, EN[i], 'Saudi', num(pay[i], 3), num(1000, 3), num(400, 3), num(pay[i] + 1400, 3), fours(iban(i))] for i in range(8)] + [['Total', '', '', num(sum(pay), 3), num(8000, 3), num(3200, 3), num(sum(pay) + 11200, 3)], [], ['Prepared by: Payroll office', '', '', '', 'Approved by: Finance']],
    {'merge': ['A1:H1', 'A3:C3', 'D3:G3', 'A13:C13']})], rows=8, first=5, last=12, left=2, head=['Employee No', 'Employee Name', 'Employee Nationality', 'Salary Basic', 'Salary Housing', 'Salary Transport', 'Salary Net', 'Bank IBAN'], roles={'Employee Name': 'name'}, amounts=['Salary Basic', 'Salary Housing', 'Salary Transport', 'Salary Net'])
excel('payroll-arabic.xlsx', [('الرواتب', [['كشف رواتب شهر ديسمبر 2026'], ['م', 'اسم الموظف', 'القسم', 'الراتب الأساسي', 'بدل سكن', 'صافي الراتب']] + [[i + 1, AR[i], ['المالية', 'المبيعات'][i % 2], num(pay[i], 4), num(1000, 4), num(pay[i] + 1000, 4)] for i in range(8)] + [['الإجمالي', '', '', num(sum(pay), 4), num(8000, 4), num(sum(pay) + 8000, 4)], ['المدير المالي', '', '', 'الختم']],
    {'merge': ['A1:F1', 'A11:C11']})], rows=8, first=3, last=10, left=2, head=['م', 'اسم الموظف', 'القسم', 'الراتب الأساسي', 'بدل سكن', 'صافي الراتب'], roles={'اسم الموظف': 'name'}, amounts=['الراتب الأساسي', 'بدل سكن', 'صافي الراتب'])
text('payroll-two-headings.csv', [['Employee', '', 'Salary', '', '', 'Bank'], ['ID', 'Name', 'Basic', 'Allowance', 'Total', '']] + [[f'E-{i+1:03d}', EN[i], pay[i], 500, pay[i] + 500, 'Bank of the Dunes'] for i in range(8)] + [['', 'Grand Total', sum(pay), 4000, sum(pay) + 4000, '']], rows=8, first=3, last=10, left=1, head=['Employee ID', 'Employee Name', 'Salary Basic', 'Salary Allowance', 'Salary Total', 'Bank'], roles={'Employee Name': 'name'})
excel('payroll-subtotals.xlsx', [('Sheet1', [['Department', 'Employee name', 'Net salary']] + [['Finance' if k == 0 else '', EN[k], pay[k]] for k in range(4)] + [['Subtotal', '', sum(pay[:4])]] + [['Sales' if k == 4 else '', EN[k], pay[k]] for k in range(4, 8)] + [['Subtotal', '', sum(pay[4:])], ['Grand total', '', sum(pay)], ['Number of employees', '', 8]], {'merge': ['A2:A5', 'A7:A10']})], rows=8, first=2, last=10, left=4, cells=[[3, 0, 'Finance'], [4, 0, 'Sales']])
# 5 to 9: banks
text('bank-export.csv', [['Bank of the Dunes'], ['Account name:', 'Palm Shade Trading Est.'], ['Account number:', '7001000100'], ['From 01/12/2026 to 31/12/2026'], [], ['Value date', 'Beneficiary name', 'Beneficiary IBAN', 'Amount', 'Currency', 'Reference']]
    + [[f'{27 + i % 3}/12/2026', EN[i].upper()[:18], iban(i), f'{pay[i] + 1400 + (500 if i == 1 else 0):,.2f}', 'SAR', f'FT26{i:06d}'] for i in range(8)] + [['', 'TOTAL', '', f'{sum(pay) + 11700:,.2f}', 'SAR', ''], ['Page 1 of 1']], rows=8, first=7, last=14, left=2, head=['Value date', 'Beneficiary name', 'Beneficiary IBAN', 'Amount', 'Currency', 'Reference'], roles={'Beneficiary name': 'name'}, amounts=['Amount'])
text('bank-statement.csv', [['Statement of account'], ['Date', 'Description', 'Debit', 'Credit', 'Balance']] + [[f'0{i+1}/12/2026', 'Salary ' + EN[i], f'{pay[i]:.2f}', '', f'{90000 - sum(pay[:i+1]):.2f}'] for i in range(5)] + [['Closing balance', '', '', '', '64599.50']], sign=';', rows=6, first=3, head=['Date', 'Description', 'Debit', 'Credit', 'Balance'])
text('bank-pages.csv', sum([[['Transfers of December'], ['Name', 'Account No', 'Amount']] + [[EN[k], 7001 + k, pay[k]] for k in range(page * 4, page * 4 + 4)] + [[f'Page {page + 1} of 2'], []] for page in range(2)], []) + [['*** End of report ***']], rows=8, first=3, left=5, last=14)
text('bank-bars.txt', [['Name', 'IBAN', 'Amount', '']] + [[EN[i], fours(iban(i)), pay[i], ''] for i in range(8)], sign='|', rows=8, head=['Name', 'IBAN', 'Amount'])
text('bank-fixed-zeros.csv', [['Beneficiary', 'Account', 'Amount']] + [[EN[i], f'{7001 + i:012d}', f'{pay[i]:013.2f}'] for i in range(8)], rows=8, amounts=['Amount'], cells=[[0, 1, '000000007001']])
# 10 to 14: letters
text('arabic-windows.csv', [['الرقم', 'الاسم', 'المدينة', 'المبلغ']] + [[i + 1, AR[i], 'الرياض', f'{pay[i]:.2f} ريال'] for i in range(8)] + [['', 'الإجمالي', '', f'{sum(pay):.2f} ريال']], 'windows-1256', ';', rows=8, left=1, head=['الرقم', 'الاسم', 'المدينة', 'المبلغ'], amounts=['المبلغ'], cells=[[7, 1, AR[7]]])
text('arabic-iso.csv', [['الاسم', 'الجنسية']] + [[n, 'سعودي'] for n in AR], 'iso-8859-6', rows=8, cells=[[1, 0, AR[1]]])
text('unicode-text.txt', [['Name', 'City', 'Mobile']] + [[AR[i], 'جدة', phone(i)] for i in range(8)], 'utf-16', '\t', rows=8, cells=[[2, 0, AR[2]], [2, 2, phone(2)]])
text('damaged-letters.csv', '\r\n'.join(['Name,City'] + [f'{n},جدة'.encode('utf-8').decode('windows-1252', 'replace') for n in ('سلمى عادل', 'بدر سالم')]), rows=2, cells=[[1, 0, 'بدر سالم']])
excel('direction-marks.xlsx', [('Sheet1', [['Name', 'Mobile', 'Amount']] + [[f'\u202b{AR[i]}\u202c', f'\u200e{phone(i)}\u200e', f'\u200f{east(f"{pay[i]:,.2f}")}\u200f'] for i in range(8)], {})], rows=8, cells=[[0, 0, AR[0]], [0, 1, phone(0)]], amounts=['Amount'])
# 15 to 21: dates
text('dates-day-first.csv', [['Name', 'Birth date']] + [[EN[i], f'{i+13}/0{i+1}/1990'] for i in range(8)], rows=8)
text('dates-month-first.csv', [['Name', 'Birth date']] + [[EN[i], f'0{i+1}/{i+13}/1990' if i else '01/13/1991'] for i in range(8)], rows=8)
excel('dates-real.xlsx', [('Sheet1', [['Name', 'Date of birth', 'Start']] + [[EN[i], num(32874 + 13 + i, 6), num(0.354166667, 7)] for i in range(8)], {})], rows=8, cells=[[0, 1, '1990-01-14'], [0, 2, '08:30']])
excel('dates-1904.xlsx', [('Sheet1', [['Name', 'Birth date'], [EN[0], num(32875 - 1462, 1)], [EN[1], num(33000 - 1462, 1)]], {})], start1904=True, rows=2, cells=[[0, 1, '1990-01-02']])
text('dates-words.csv', [['Name', 'Hire date']] + [[EN[i], f'{i+3} {["Jan", "February", "مارس", "أبريل", "May", "حزيران", "Jul", "أغسطس"][i]} 2020'] for i in range(8)], rows=8)
text('dates-hijri.csv', [['الاسم', 'تاريخ الميلاد']] + [[AR[i], east(f'{i+3}/0{i+1}/1410') + ' هـ'] for i in range(8)], rows=8)
text('dates-hijri-words.csv', [['Name', 'Birth date']] + [[EN[i], f'{i+3} {["محرم", "صفر", "ربيع الأول", "ربيع الآخر", "جمادى الأولى", "جمادى الآخرة", "رجب", "شعبان"][i]} {1410 if i != 3 else 1411}'] for i in range(8)], rows=8)
# 22 to 25: amounts
said = ['5,000.00 SAR', '6200 ريال', east('4,800.50'), 'SR 7,100', '(5,300.00)', '6900-', '4.500,00', '8 000']
text('amounts-as-written.csv', [['Name', 'Amount']] + [[EN[i], said[i]] for i in range(8)], rows=8, amounts=['Amount'])
excel('amounts-real.xlsx', [('Sheet1', [['Employee', 'Salary']] + [[EN[i], num(pay[i] * (-1 if i in (4, 5) else 1), 9)] for i in range(8)], {})], rows=8, amounts=['Salary'], cells=[[4, 1, '-5300']])
text('amounts-two-moneys.csv', [['Name', 'Amount'], [EN[0], 'USD 500'], [EN[1], '500 SAR'], [EN[2], 'لا يوجد'], [EN[3], '0.00'], [EN[4], 'see note 3']], rows=5)
excel('amounts-as-text.xlsx', [('Sheet1', [['Name', 'Staff number', 'Mobile', 'Amount']] + [[EN[i], f'{i+1:05d}', '07700900%03d' % i, f'{pay[i]:.2f}'] for i in range(8)], {})], rows=8, amounts=['Amount'], cells=[[0, 1, '00001'], [0, 2, '07700900000']])
# 26 to 30: columns
excel('empty-columns.xlsx', [('Sheet1', [[], ['', 'Name', '', '', 'City', '', 'Salary']] + [['', EN[i], '', '', 'Jeddah', '', pay[i]] for i in range(8)], {})], rows=8, first=3, head=['Name', 'City', 'Salary'])
text('same-heading-twice.csv', [['Name', 'Amount', 'Date', 'Amount', 'Date']] + [[EN[i], pay[i], '01/12/2026', pay[i] + 1, '31/12/2026'] for i in range(8)], rows=8, head=['Name', 'Amount', 'Date', 'Amount (2)', 'Date (2)'])
excel('two-languages.xlsx', [('Sheet1', [['رقم الموظف', 'اسم الموظف', 'الراتب'], ['Employee No', 'Employee Name', 'Salary'], ['(1)', '(2)', '(3)']] + [[num(i + 7, 8), AR[i], pay[i]] for i in range(8)], {})], rows=8, first=4, head=['رقم الموظف Employee No', 'اسم الموظف Employee Name', 'الراتب Salary'], cells=[[0, 0, 'EMP-0007']], roles={'اسم الموظف Employee Name': 'name'})
excel('number-groups.xlsx', [('Sheet1', [['Name', 'Mobile', 'ID']] + [[EN[i], num(2025550100 + i, 5), num(41 + i, 2)] for i in range(8)], {})], rows=8, cells=[[0, 1, '202 555 0100'], [0, 2, '0000000041']])
text('no-headings.csv', [[EN[i], 7001 + i, pay[i]] for i in range(8)], rows=8, first=1, headAt=-1, left=0)
# 31 to 36: other programs
excel('other-program.xlsx', [('Sheet1', [['Name', 'City']] + [[n, 'مكة'] for n in AR], {})], x='x:', quote="'", place='book/', inline=True, rows=8, cells=[[0, 0, AR[0]]])
excel('other-paths.xlsx', [('Sheet1', [['Name', 'City']] + [[n, 'Abha'] for n in EN], {})], absolute=True, rows=8, cells=[[0, 0, EN[0]]])
excel('formulas.xlsx', [('Sheet1', [['Name', 'City', 'Total']] + [[{'t': 'str', 'f': 'A1&B1', 'v': EN[i]}, {'t': 'e', 'v': '#N/A'} if i == 2 else 'Taif', {'t': 'n', 'v': pay[i]}] for i in range(8)], {})], rows=8, cells=[[0, 0, EN[0]], [2, 1, ''], [2, 2, '4800.5']])
excel('hidden-sheet.xlsx', [('Staff', [['Name', 'City']] + [[n, 'Hail'] for n in EN], {'hide': {3, 4}}), ('Codes', [['x', 'y'], ['1', '2']], {'state': 'hidden'})], rows=6, hidden=2, last=9)
text('quotes.csv', 'sep=;\r\n"Name";"Address";"City"\r\n' + ''.join(f'"{n}";"Building 4;\nsecond ""blue"" door";"Tabuk"\r\n' for n in EN), rows=8, cells=[[1, 1, 'Building 4;\nsecond "blue" door']])
text('empty-lines.csv', [['Name', 'City'], [], [EN[0], 'Abha'], ['', ''], [EN[1], 'Abha'], [], ['-----', '-----']], rows=2, first=3, last=5, left=1)
# 37 to 41: lists without people
excel('invoices.xlsx', [('Invoices', [['Invoice no', 'Invoice date', 'Supplier', 'Invoice total']] + [[f'INV-{1001+i}', num(46357 + i, 1), 'Palm Shade Trading Est.', num(100 * (i + 1), 3)] for i in range(8)] + [['', '', 'Total', num(3600, 3)]], {})], rows=8, left=1, amounts=['Invoice total'])
text('invoices-ledger.csv', [['Invoice', 'Date', 'Amount']] + [[f'inv {1001+i}', f'{(i + 1):02d}/12/2026', 100 * (i + 1) + (50 if i == 5 else 0)] for i in range(8)] + [['Sum', '', 3650]], rows=8, left=1)
text('two-columns-of-numbers.csv', [['Item code', 'Quantity']] + [[f'{i+1:06d}', i * 3] for i in range(8)], rows=8, cells=[[0, 0, '000001']])
text('firms.csv', [['Supplier', 'VAT number', 'Amount'], ['Total Palm Trading Est.', '300000000000001', '100'], ['Total', 'V-7', '200'], ['مؤسسة الإجمالي الأزرق', '300000000000002', '300'], ['Blue Lamp Co. Ltd', '300000000000009', '50'], ['Total', '', '650']], rows=4, left=1)
text('names-and-total.txt', '\n'.join(AR + ['العدد الإجمالي: 8', 'الإجمالي: 8']), rows=9, left=1, headAt=-1)
# 42 to 51: refused, each with its own sentence
bad('bank-web.xls', '<html><body><table><tr><td>Name</td></tr></table></body></html>'.encode(), 'old-excel'); bad('excel-2003.xls', b'<?xml version="1.0"?><Workbook xmlns="urn:schemas-microsoft-com:office:spreadsheet"/>', 'old-excel')
def packed(*names):
    f = io.BytesIO()
    with zipfile.ZipFile(f, 'w', zipfile.ZIP_DEFLATED) as z:
        for n in names: z.writestr(n, '<x/>' * 200)
    return f.getvalue()
bad('libre-office.ods', packed('mimetype', 'content.xml'), 'not-a-list'); bad('binary.xlsb', packed('[Content_Types].xml', 'xl/workbook.bin'), 'not-a-list'); bad('mac.numbers', packed('Index/Document.iwa'), 'not-a-list')
with open(os.path.join(office, 'payroll-merged.xlsx'), 'rb') as f: whole = f.read()
bad('half-a-download.xlsx', whole[:len(whole) // 2], 'broken'); bad('only-total.csv', 'Name,Amount\r\nTotal,0\r\n'.encode(), 'empty'); bad('only-headings.csv', 'الاسم,المبلغ\r\n'.encode('utf-8'), 'empty')
bad('scan.jpg', b'\xff\xd8\xff\xe0' + b'0' * 90, 'not-a-list'); bad('too-long.csv', ('Name,Amount\r\n' + ''.join(f'Nasser {i},{i}\r\n' for i in range(20_100))).encode(), 'big')
with open(os.path.join(office, 'expect.json'), 'w', encoding='utf-8') as f: json.dump(expect, f, ensure_ascii=False, indent=1)
