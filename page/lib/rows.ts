// Text -> rows of cells: pasted from Excel (tabs), a CSV file (comma or semicolon), a mail or a message.
import { mend, wasArabic } from './decode.ts'
import { groupBy } from './groups.ts'
import { ListError } from './list-error.ts'

/** More than any office list needs. More rows are refused and never cut off. Further columns are left out. */
export const MOST_ROWS = 20_030 // 20,000 names, a few lines above them, the headings
export const MOST_COLUMNS = 200
const LONGEST = 2_000 // letters in one cell. Everything goes into the result file again.
const MOST_LETTERS = 20_000_000 // in all cells together: a merged cell can repeat one text a million times

export function readRows(text: string): string[][] {
  const hint = /^sep=(.)\r?\n/i.exec(text) // Excel writes this line to name the separator
  const body = hint ? text.slice(hint[0].length) : text
  return tidy(inOneLine(body) ?? withoutTable(body) ?? familyFirst(body) ?? inColumns(body) ?? split(body, hint?.[1] ?? separatorOf(body)))
}

/** "Al-Otaibi, Mohammed" in every line: one column of names, not two columns. */
function familyFirst(text: string): string[][] | undefined {
  if (/[\t;|"]/.test(text)) return undefined
  const lines = linesOf(text)
  const turned = lines.filter(line => /^(?:(?:al|el|bin|de|dela|ال|آل)[\s-]+)?[^\s,،\d]+\s*[,،]\s*[^,،\d@]+$/iu.test(line)).length
  const heading = /name|اسم|city|town|مدين|mobile|phone/i.test(lines[0] ?? '')
  return lines.length && !heading && turned >= 0.8 * lines.length ? allLines(text).map(line => [line]) : undefined
}

/** "Huda Al-Warraq <huda@example.com>", also with the family name first */
const IN_A_MAIL = /^"?([^<>",]+(?:, [^<>",]+)?)"?\s*<([^<>\s]+@[^<>\s]+)>$/
/** "هدى الوراق: 07700900141", "Huda Al-Warraq huda@example.com" */
const IN_A_MESSAGE = /^([^,،|<>@]*?)[\s:،–-]*(\+?[\d٠-٩]{2}[\d٠-٩ ()-]{6,20}|\w[^\s<>@]*@[^\s<>@]+)$/
const DIRECTION = /[\u200E\u200F\u202A-\u202E\u2066-\u2069]/g // stands around numbers that were copied out of a message

/** An empty line stays an empty row, so that every row keeps its number in the file. */
const allLines = (text: string): string[] => text.split(/\r\n|\n|\r/).map(line => line.replace(DIRECTION, '').trim())
const linesOf = (text: string): string[] => allLines(text).filter(Boolean)

/** "Mohammed Ali, Sara Khan, Khalid Omar": as many people as there are names. "Al Harbi, Huda" is one, and so is a name with a job. */
function inOneLine(text: string): string[][] | undefined {
  const [line = '', ...more] = linesOf(text), parts = line.replace(/[.،,;؛]$/, '').split(/[,،;؛|]/).map(part => part.trim())
  if (more.length || parts.length < 2 || line.includes('\t') || line.length > 100 * parts.length) return undefined
  const isName = (part: string): boolean => /^[^\d٠-٩@<>:/]+$/.test(part) && part.split(/\s+/).length > 1
  const isTurned = parts.length === 2 && /^(al|el|آل)\s+\S+$/i.test(parts[0]!)
  const inOneScript = new Set(parts.map(wasArabic)).size === 1 // «هدى الوراق, Huda Al-Warraq» is one person
  return inOneScript && parts.every(isName) && !isTurned ? parts.map(part => [part]) : undefined
}

/**
 * Columns that are only made of spaces, as they come out of a PDF or a mail. Most lines have the same number of them. In a line with
 * fewer something is missing, and a number shows in which column the others stand.
 */
function inColumns(text: string): string[][] | undefined {
  const lines = text.includes('\t') || agreementOf(text).lines > 0.6 ? [] : linesOf(text)
  if (!lines.length || lines.length > MOST_ROWS) return undefined
  const rows = lines.map(line => line.split(/[ \u00a0\u2002\u2003]{2,}/)), often = groupBy(rows, ({ length }) => length)
  const [usual] = [...often].reduce((most, one) => (one[1].length > most[1].length ? one : most))
  const full = rows.filter(({ length }) => length === usual), isNumber = (cell = ''): boolean => /@|(\p{N}[ -]?){5}/u.test(cell)
  const numbers = Array.from({ length: usual }, (_, i) => full.filter(row => isNumber(row[i])).length * 2 > full.length)
  const isWide = usual > 2 || numbers.includes(true) || lines.filter(line => /\S {3,}\S/.test(line)).length * 2 > lines.length
  if (usual < 2 || full.length < 0.6 * rows.length || !isWide) return undefined
  const whole = rows.map(row => {
    if (row.length >= usual) return row
    const cells: string[] = []
    row.forEach((cell, i) => {
      while (isNumber(cell) !== numbers[cells.length] && usual - cells.length > row.length - i) cells.push('')
      cells.push(cell)
    })
    return cells
  })
  return allLines(text).map(line => (line ? whole.shift()! : []))
}

/** People without a table: one in each line of a message, or one behind the other as a mail names those who get it. */
function withoutTable(text: string): string[][] | undefined {
  if (text.includes('\t')) return undefined
  const entries = text.replace(/>\s*,/g, '>;').split(/[;\r\n]+/).map(entry => entry.replace(DIRECTION, '').trim()).filter(Boolean)
  if (entries.filter(entry => entry.length <= 200 && entry.split(/ {2,}/).length > 2).length * 2 > entries.length) return undefined // these are columns
  const people = entries.map(entry => {
    if (entry.length > 120) return undefined
    const [, name = '', contact = ''] = IN_A_MAIL.exec(entry) ?? IN_A_MESSAGE.exec(entry) ?? []
    return /\p{L}/u.test(name) && (/[\s:@]/.test(entry)) ? [name.trim(), contact] : undefined // INV-2026-00105 is one number
  })
  const names = people.flatMap(person => person?.[0] ?? [])
  if (names.length > 2 && new Set(names).size * 2 <= names.length) return undefined // INV 2026-00105, INV 2026-00106: the word belongs to the number
  if (people.filter(Boolean).length < 0.8 * entries.length || entries.length > MOST_ROWS) return undefined
  const all = entries.map((entry, i) => people[i] ?? [entry, '']), lines = allLines(text)
  return lines.filter(Boolean).length === all.length ? lines.map(line => (line ? all.shift()! : [])) : all
}

/**
 * The sign that cuts the most lines into the same number of cells, and how many of the lines it does. Signs between quotes do not count.
 * An Arabic comma stands inside of titles, too, so it only counts when most lines have it.
 */
function agreementOf(text: string): { sign: string; lines: number } {
  const lines = text.slice(0, 50_000).replace(/"(?:[^"]|"")*"/g, 'x').split(/\r\n|\n|\r/).filter(line => line.trim()).slice(0, 50)
  if (lines.some(line => line.includes('\t'))) return { sign: '\t', lines: 1 }
  const agreement = (sign: string) => {
    const counts = lines.map(line => line.split(sign).length - 1).filter(n => n > 0)
    const most = Math.max(0, ...counts.map(n => counts.filter(other => other === n).length)) + counts.length / 1000
    return sign === '،' && most < 0.6 * lines.length ? 0 : most
  }
  const sign = [',', ';', '|', '،'].reduce((best, sign) => agreement(sign) > agreement(best) ? sign : best)
  return { sign, lines: agreement(sign) / Math.max(1, lines.length) }
}
const separatorOf = (text: string): string => agreementOf(text).sign

function split(text: string, separator: string): string[][] {
  const rows: string[][] = [[]]
  for (let at = 0; ; ) {
    const [cell, end] = text[at] === '"' ? quoted(text, at, separator) : plain(text, at, separator)
    rows.at(-1)!.push(cell)
    if (end >= text.length) return rows
    if (text[end] === separator) at = end + 1
    else {
      at = end + (text.startsWith('\r\n', end) ? 2 : 1)
      if (at >= text.length) return rows
      if (rows.length === MOST_ROWS) {
        if (text.slice(at).replaceAll(separator, '').replaceAll('"', '').trim()) throw new ListError('big')
        return rows // only empty rows are left
      }
      rows.push([])
    }
  }
}

function plain(text: string, from: number, separator: string): [string, number] {
  let end = from
  while (end < text.length && text[end] !== separator && text[end] !== '\n' && text[end] !== '\r') end++
  return [text.slice(from, end), end]
}

/** A quoted cell may hold line breaks and "" for one quote. A quote that never closes is just a sign. */
function quoted(text: string, from: number, separator: string): [string, number] {
  for (let at = from + 1; ; at += 2) {
    at = text.indexOf('"', at)
    if (at < 0) return plain(text, from, separator)
    if (text[at + 1] === '"') continue
    const [rest, end] = plain(text, at + 1, separator)
    return [text.slice(from + 1, at).replaceAll('""', '"') + rest, end]
  }
}

const tooWide = new WeakSet<string[][]>()
/** Empty rows at the end and columns that are empty everywhere say nothing. Every row gets the same length. */
export function tidy(rows: string[][]): string[][] {
  let last = rows.length
  while (last && rows[last - 1]!.every(cell => !cell.trim())) last--
  const used = rows.slice(0, last)
  const all = used.reduce((widest, row) => Math.max(widest, row.findLastIndex(cell => cell.trim()) + 1), 0), width = Math.min(MOST_COLUMNS, all)
  const table = used.map(row => Array.from({ length: width }, (_, i) => row[i] ?? ''))
  if (all > MOST_COLUMNS) tooWide.add(table)
  return table
}

/**
 * The last step for every list: garbled letters are put right, and nothing is left that could hold up the page. mended: in how
 * many cells that was needed. cut: how many cells were too long. wide: there were more columns than we take.
 */
export function mendRows(rows: string[][]): { rows: string[][]; mended: number; cut: number; wide: boolean } {
  let mended = 0, letters = 0, cut = 0
  const right = rows.map(row => row.map(all => {
    const cell = all.slice(0, 2 * LONGEST), better = mend(cell) // a garbled letter takes two places
    letters += cell.length
    if (letters > MOST_LETTERS) throw new ListError('big')
    if (better) mended++
    const whole = (better ?? cell).replace(DIRECTION, '') // the marks around numbers are no part of them
    if (whole.length > LONGEST || all.length > cell.length) cut++
    return whole.slice(0, LONGEST)
  }))
  return { rows: right, mended, cut, wide: tooWide.has(rows) }
}
