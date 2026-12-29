// Opens a file, and finds the list inside a sheet: which lines are the headings, which are entries, and which only look like entries.
import { decode } from './decode.ts'
import { ListError } from './list-error.ts'
import { mendRows, readRows } from './rows.ts'
import { openXlsx, type Sheet } from './xlsx.ts'

/** What a file is follows from its first bytes, never from its name. */
export async function openFile(bytes: Uint8Array): Promise<Sheet[]> {
  const starts = (...signs: number[]): boolean => signs.every((sign, i) => bytes[i] === sign)
  if (!bytes.length) throw new ListError('empty')
  if (starts(0x50, 0x4b, 3, 4)) return openXlsx(bytes)
  if (starts(0xd0, 0xcf, 0x11, 0xe0)) {
    const isLocked = new TextDecoder('utf-16le').decode(bytes.subarray(0, 200_000)).includes('EncryptedPackage')
    throw new ListError(isLocked ? 'locked' : 'old-excel')
  }
  const others = [[0x25, 0x50, 0x44, 0x46], [0x89, 0x50, 0x4e, 0x47], [0xff, 0xd8, 0xff], [0x47, 0x49, 0x46], [0x52, 0x61, 0x72], [0x1f, 0x8b]]
  if (others.some(signs => starts(...signs))) throw new ListError('not-a-list') // PDF, pictures, packed files
  const { text } = decode(bytes)
  if (/^\s*(<!doctype html|<html|<table|<\?xml|\{\\rtf)/i.test(text)) throw new ListError('old-excel') // web pages named .xls
  if (/[\u0000-\u0008]/.test(text.slice(0, 5000))) throw new ListError('not-a-list')
  return openText(text)
}

export function openText(text: string): Sheet[] {
  const rows = mendRows(readRows(text))
  if (!rows.rows.length) throw new ListError('empty')
  const table = { ...rows, hiddenRows: 0, numbers: rows.rows.map((_, i) => i + 1) }
  return [{ name: '', hidden: false, read: async () => table }]
}

/**
 * headAt: the first line of the headings, -1 if there are none. rows: the entries. places: where each of them stands in the lines
 * that came in. columns: the same for the columns, because empty ones are left out. left: the lines below the headings that are no
 * entries: totals, headings that are repeated on every page, "Page 1 of 3".
 */
export type Frame = { headAt: number; head: string[]; rows: string[][]; places: number[]; columns: number[]; left: number[] }

/** headings: true or false if the person said so. */
export function frameOf(lines: string[][], headings?: boolean): Frame {
  const found = headings === false ? -1 : findHeadings(lines), at = headings && found < 0 ? 0 : found
  let top = at, end = at
  if (at >= 0 && isSecond(lines[at]!, lines[at + 1])) end = at + 1
  else if (at > 0 && isGroupLine(lines[at - 1]!, lines[at]!)) top = at - 1
  const heads = at < 0 ? [] : lines.slice(top, end + 1), titles = new Set(lines.slice(0, Math.max(0, top)).map(sameLine))
  if (isCounting(lines[end + 1])) end++ // (1) (2) (3) under the headings of a form

  const width = lines[0]?.length ?? 0, entries: number[] = [], left: number[] = []
  const isHeadAgain = (line: string[]): boolean => heads.some(head => filled(head).length > 1 && sameLine(head) === sameLine(line)) ||
    heads.length === 1 && width === 1 && sameLine(heads[0]!) === sameLine(line)
  const all = lines.map((_, i) => i).filter(i => i > end && lines[i]!.some(cell => cell.trim()))
  const usual = usualOf(all.map(i => filled(lines[i]!).length)), last = all.filter(i => !isEndLine(lines[i]!, usual)).at(-1)
  let total = -1
  for (const i of all) if (isTotal(lines[i]!, usual, i === last)) total = i
  for (const i of all) {
    const line = lines[i]!, count = filled(line).length
    const no = isHeadAgain(line) || (count > 0 && titles.has(sameLine(line)) && count < usual) || isTotal(line, usual, i === last) ||
      isEndLine(line, usual) || (total >= 0 && i > total && count * 3 <= usual)
    ;(no ? left : entries).push(i)
  }

  const title = (column: number): string => joined(heads.length === 2 ? [groupsOf(heads[0]!, heads[1]!)[column]!, heads[1]![column]!] : heads.map(head => head[column]!))
  const columns = Array.from({ length: width }, (_, c) => c).filter(c => title(c) || entries.some(i => lines[i]![c]!.trim()))
  return { headAt: top, head: apart(columns.map(title)), rows: entries.map(i => columns.map(c => lines[i]![c]!)), places: entries, columns, left }
}

// ---- words

/** Small letters, one form of alef, no vowel marks, no signs: "الإجمالي:" is اجمالي with its article. */
export const plainWords = (text: string): string => text.normalize('NFKC').toLowerCase().replace(/[\p{M}\p{Cf}\u0640]/gu, '')
  .replace(/[٠-٩۰-۹]/g, digit => String(digit.charCodeAt(0) & 15)).replace(/[أإآٱ]/g, 'ا').replace(/ة/g, 'ه').replace(/ى/g, 'ي').replace(/['’]/g, '')
  .replace(/[^\p{L}\p{N}#]+/gu, ' ').trim()

const LATIN = new Set((`no nr num number numbers id code name names first middle last second third fourth full family father fathers grandfather surname given ` +
  `english arabic latin employee employees emp staff worker workers person customer customers client clients supplier suppliers vendor vendors beneficiary holder payee ` +
  `company companies account acc acct bank iban swift bic branch city town region area district country nationality department dept section ` +
  `division unit project site location job title position designation occupation profession role grade level class salary basic net gross ` +
  `total totals pay wage wages amount value price cost quantity qty rate allowance allowances housing transport transportation food other overtime ` +
  `hours days deduction deductions bonus commission gosi insurance vat tax discount balance debit credit currency sar sr usd aed date day month year ` +
  `birth dob joining join hire start end expiry expiration due payment paid transfer invoice invoices order po purchase reference ref ` +
  `description details particulars narration item items product sku barcode serial sl sr sn s seq status type category gender sex age ` +
  `marital phone mobile tel telephone cell whatsapp email e mail address notes note remarks remark comments signature iqama national ` +
  `identity passport residence permit contract contact in of the and by per on for to system badge legal registration commercial cr`).split(' '))
const ARABIC = new Set((`رقم ارقام اسم اسماء كامل رباعي ثلاثي اول ثاني ثالث رابع اخير اب جد عائله لقب موظف موظفين موظفون وظيفي وظيفه مهنه مسمي منصب عميل عملاء مورد ` +
  `موردين موردون مستفيد مستفيدين شركه شركات مؤسسه منشاه صاحب حساب بنك بنكي مصرف ايبان دولي فرع مدينه منطقه حي دوله جنسيه قسم اداره مشروع ` +
  `موقع راتب رواتب اجر اساسي صافي اجمالي مجموع مبلغ قيمه سعر كميه بدل بدلات سكن نقل مواصلات اضافي اخري خصم خصومات حسميات استقطاعات ` +
  `مكافاه مكافات تامين تامينات اجتماعيه ضريبه ضريبي رصيد مدين دائن عمله ريال تاريخ يوم شهر سنه ميلاد تعيين التحاق مباشره انتهاء ` +
  `استحقاق مستحق دفع تحويل فاتوره فواتير طلب امر شراء مرجع مرجعي بيان وصف تفاصيل صنف منتج رمز كود باركود تسلسل تسلسلي مسلسل م ت حاله نوع فئه ` +
  `درجه جنس عمر جوال هاتف تليفون موبايل بريد الكتروني ايميل عنوان ملاحظات ملاحظه توقيع هويه اقامه جواز سفر سجل تجاري وطنيه وطني ` +
  `عربي عربيه انجليزي انجليزيه لاتينيه لغه عقد من في هاتفي متحرك`).split(' '))
const isKnown = (word: string): boolean => word === '#' || LATIN.has(word) || ARABIC.has(word) || ARABIC.has(word.replace(/^و?(?:بال|لل|ال|ب|ل|و)/, ''))

const isName = (words: string): boolean => /(?:^| )names?$|^(?:ال)?(?:اسم|اسماء)(?: |$)/.test(words) && words.split(' ').length <= 6
function isHeading(cell: string): boolean {
  if (/[:：]\s*[^\s:]/.test(cell) || cell.length > 80) return false // "Customer name: ..." is a line above the list
  const words = plainWords(cell)
  if (!words) return false
  if (/\d/.test(words)) return /^[^\d]+ [1-9]$/.test(words) && isKnown(words.split(' ')[0]!) // "Allowance 2"
  return isName(words) || /^(?:تاريخ|رقم) /.test(words) && words.split(' ').length <= 6 || words.split(' ').every(isKnown)
}

/** The different texts of a line: a merged cell gives its text to every column that it covers. */
const filled = (line: string[]): string[] => [...new Set(line.map(cell => cell.trim()).filter(Boolean))]
const sameLine = (line: string[]): string => line.map(plainWords).join('|')
const isNumber = (cell: string): boolean => /\p{N}/u.test(cell) && !/\p{L}{2}/u.test(cell)
const usualOf = (counts: number[]): number => {
  const often = new Map<number, number>()
  for (const n of counts) often.set(n, (often.get(n) ?? 0) + 1)
  return [...often].reduce((most, one) => (one[1] > most[1] ? one : most), [0, 0])[0]
}

// ---- headings

const FIRST = 30 // so many lines can stand above the headings

function findHeadings(lines: string[][]): number {
  let best = -1, most = 0
  lines.slice(0, FIRST).forEach((line, i) => {
    const texts = filled(line), hits = texts.filter(isHeading).length
    if (texts.length === 1 && (line.filter(cell => cell.trim()).length > 1 || (i > 0 && !isName(plainWords(texts[0]!))))) return // a title
    if (hits > most && hits * 2 >= texts.length) { best = i; most = hits }
  })
  if (best >= 0) return best
  // unknown words above a column of numbers are headings too
  const next = lines.slice(1, 8), first = lines[0] ?? []
  const isAbove = (cell: string, c: number): boolean =>
    !!cell.trim() && !isNumber(cell) && next.every(line => !line[c]?.trim() || isNumber(line[c]!)) && next.some(line => line[c]?.trim())
  return next.length > 2 && first.some(isAbove) ? 0 : -1
}

const isMerged = (line: string[]): boolean => line.some((cell, c) => cell.trim() && cell === line[c + 1])

/** Is the line below the headings a second line of headings: "Salary" above "Basic", or the same in English? */
function isSecond(head: string[], line?: string[]): boolean {
  const texts = filled(line ?? []), hits = texts.filter(isHeading).length
  if (!texts.length || texts.some(isNumber) || sameLine(head) === sameLine(line!) || filled(head).length < 2) return false
  return hits >= 2 && hits * 3 >= texts.length * (isMerged(head) ? 1.5 : 2)
}

/** Is the line above the headings a line of groups: "Employee" above "No" and "Name"? A title is not. */
function isGroupLine(line: string[], head: string[]): boolean {
  const texts = filled(line), hits = texts.filter(isHeading).length
  if (!texts.length || texts.some(cell => /\d/.test(plainWords(cell)))) return false
  if (texts.length === 1) return !line[0]!.trim() && hits === 1 && head.some((cell, c) => cell.trim() && line[c]!.trim())
  return hits >= 2 && hits * 3 >= texts.length * (isMerged(line) ? 1.5 : 2)
}

/** A CSV file loses which cells were merged: "Salary" then stands above its first column only. */
function groupsOf(groups: string[], below: string[]): string[] {
  if (isMerged(groups)) return groups
  let group = ''
  return groups.map((cell, c) => {
    if (cell.trim()) { group = below[c]!.trim() ? cell : ''; return cell }
    return below[c]!.trim() ? group : ''
  })
}

const cleaned = (cell: string): string => cell.replace(/[\p{Cf}_*:]+/gu, ' ').replace(/\s+/g, ' ').trim()
function joined(parts: string[]): string {
  const [first = '', second = ''] = parts.map(cleaned)
  if (!first || !second) return first || second
  return ` ${plainWords(second)} `.includes(` ${plainWords(first)} `) ? second : ` ${plainWords(first)} `.includes(` ${plainWords(second)} `) ? first : `${first} ${second}`
}

/** The same heading twice: Amount, Amount (2). */
function apart(head: string[]): string[] {
  const seen = new Map<string, number>()
  return head.map(text => {
    const n = (seen.get(text) ?? 0) + 1
    seen.set(text, n)
    return text && n > 1 ? `${text} (${n})` : text
  })
}

function isCounting(line: string[] = []): boolean {
  const cells = line.map(plainWords).filter(Boolean)
  return cells.length > 2 && cells.every((cell, i) => cell === String(i + 1))
}

// ---- lines that are no entries

const TOTAL = /^(?:(?:grand|sub|net) ?)?totals?(?: |$)|^sum(?: |$)|^(?:ال)?(?:مجموع|اجمالي|اجماليات|جمله)(?: |$)/
const COUNT = /^(?:number|no|count|total number) of |^count(?: |$)|^عدد /
const FIRM = /(?:^| )(?:co|company|est|ltd|llc|inc|corp|group|trading|شركه|مؤسسه|للتجاره|التجاريه|للمقاولات)(?: |$)/
const MONEY = /^(?:sar|sr|s r|aed|usd|eur|gbp|kwd|qar|bhd|omr|egp|ريال|ريال سعودي|ر س|درهم|دينار|جنيه|دولار|dr|cr)$/

/** The total of a column, also in the middle of a list. A firm that is only called "Total" stays, unless it stands in the last line. */
function isTotal(line: string[], usual: number, isLast: boolean): boolean {
  const texts = filled(line).map(plainWords), word = texts.find(text => TOTAL.test(text) || COUNT.test(text))
  if (!word || FIRM.test(word)) return false
  const others = texts.filter(text => text !== word)
  if (!others.every(text => /^[\d #]*$/.test(text) || TOTAL.test(text) || COUNT.test(text) || MONEY.test(text.replace(/[\d ]+/g, ' ').trim()))) return false
  if (others.length || /\d/.test(word)) return !/^totals?$/.test(word) || texts.length < usual || isLast
  return isLast || usual > 1
}

const END = /^(?:page|صفحه) \d+|^\d+ (?:of|من) \d+$|^end of |^(?:printed|generated|exported|prepared|approved|reviewed|checked) (?:by|on|at)(?: |$)|^نهايه (?:ال)?(?:تقرير|كشف|قائمه|بيان)|^(?:تمت الطباعه|تاريخ الطباعه|طبع|اعداد|اعده|اعتماد|اعتمده|راجعه|المدير المالي|مدير الموارد)(?: |$)/
function isEndLine(line: string[], usual: number): boolean {
  const texts = filled(line), words = texts.map(plainWords)
  if (!words.some(Boolean)) return true // ----- or *****
  return texts.length * 2 <= Math.max(usual, 2) && END.test(words[0]!) || usual > 2 && texts.length === 1 && /^(?:notes?|ملاحظه|ملاحظات) ./.test(words[0]!)
}
