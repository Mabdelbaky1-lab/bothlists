// What differs: the same person, but 5,000 in one list and 5,500 in the other. Only what is really different counts. A number, a date or an
// IBAN that is only written in another way is equal, and what nobody can know (two scripts, two calendars) is never called a difference.
const { tie, differences, differsOf, readAmount, readDates, amountColumns } = (() => {
  const latin = text => text.normalize('NFKC').replace(/\p{Cf}/gu, '').replace(/[٠-٩۰-۹]/g, digit => String(digit.charCodeAt(0) & 15)).replace(/٫/g, '.').replace(/[٬،]/g, ',').replace(/[−–—]/g, '-').replace(/\s+/g, ' ').trim()
  const words = text => latin(text).toLowerCase().normalize('NFD').replace(/[\p{M}\u0640'’]/gu, '').replace(/[أإآٱ]/g, 'ا').replace(/ة/g, 'ه').replace(/ى/g, 'ي').replace(/[^\p{L}\p{N}#]+/gu, ' ').trim()
  const isEmpty = text => /^(?:[-._*/\\ ]*|n ?\/ ?a|nil|none|null|لا يوجد|غير متوفر|بدون)$/i.test(latin(text))

  // ---- amounts

  const UNITS = { SAR: 'sar|s\\.?r\\.?|ر\\.? ?س\\.?|ريال(?:ات|ا)?(?: سعودي)?|saudi riyals?|riyals?|﷼|\u20c1', AED: 'aed|dhs?\\.?|درهم(?: إماراتي)?|د\\.إ\\.?', USD: 'usd|us\\$|\\$|دولار(?: أمريكي)?', EUR: 'eur|€|يورو', GBP: 'gbp|£', KWD: 'kwd|kd|د\\.ك\\.?|دينار كويتي', BHD: 'bhd|bd|د\\.ب\\.?|دينار بحريني', QAR: 'qar|ر\\.ق\\.?|ريال قطري', OMR: 'omr|ر\\.ع\\.?|ريال عماني', EGP: 'egp|ج\\.م\\.?|جنيه(?: مصري)?', JOD: 'jod|jd|د\\.أ\\.?|دينار أردني', INR: 'inr|₹|rs\\.?', PKR: 'pkr' }
  const UNIT = Object.entries(UNITS).map(([code, forms]) => [code, new RegExp(`^(?:${forms})$`, 'i')])
  /** '(5,500.50) SAR' -> { value: -5500.5, code: 'SAR', unit: 'SAR' }. Anything that is not one plain amount -> null. */
  function readAmount(text) {
    let t = latin(String(text)), sign = 1
    if (/^\(.*\)$/.test(t)) { sign = -1; t = t.slice(1, -1).trim() }
    const [, before, number, after] = /^([^\d]*?)(\d(?:[\d., ']*\d)?(?:e\+?\d{1,2})?)([^\d]*)$/i.exec(t) ?? []
    if (!number) return null
    let rest = `${before} ${after}`.replace(/فقط|لا غير|\bonly\b|\/[-=]|\.-/gi, ' ')
    if (/[-]/.test(rest)) { sign = -sign; rest = rest.replace(/-/, ' ') }
    else if (/\(/.test(before) && /\)/.test(after)) { sign = -sign; rest = rest.replace(/[()]/g, ' ') }
    if (/(?:^|\s)(?:dr|مدين)\.?(?:\s|$)/i.test(rest)) sign = -sign
    const unit = rest.replace(/(?:^|\s)(?:dr|cr|مدين|دائن)\.?(?=\s|$)/gi, ' ').replace(/\+/, ' ').replace(/\s+/g, ' ').trim()
    const code = unit ? UNIT.find(([, forms]) => forms.test(unit))?.[0] : ''
    if (code === undefined) return null
    const plain = plainNumber(number); if (plain === null) return null
    const value = sign * Number(plain)
    return Number.isFinite(value) ? { value: value || 0, code, unit } : null
  }
  /** One separator is a decimal point or stands between thousands: 5,500 and 5,50 and 5.500,00 and 12,34,567.00 */
  function plainNumber(text) {
    if (/e/i.test(text)) return /^\d(\.\d+)?e\+?\d+$/i.test(text) ? text : null
    const t = text.replace(/(\d)[ '](?=\d{3}(?!\d))/g, '$1'), marks = t.replace(/\d/g, ''), last = marks.at(-1)
    if (/[ ']/.test(marks)) return null
    if (!marks) return t
    if (marks.length === 1 && (last === '.' || !/^\d{1,3},\d{3}$/.test(t))) return last === '.' || /,\d{1,2}$/.test(t) ? t.replace(',', '.') : null
    const other = last === ',' ? '.' : ',', mixed = marks.includes(other), whole = mixed ? t.slice(0, t.lastIndexOf(last)) : t, part = mixed ? t.slice(t.lastIndexOf(last) + 1) : ''
    const groups = whole.split(mixed ? other : last)
    if ((mixed && whole.includes(last)) || groups.at(-1).length !== 3 || !groups[0] || groups[0].length > 3 || groups.slice(1, -1).some(group => group.length < 2 || group.length > 3)) return null
    return groups.join('') + (part && '.' + part)
  }

  // ---- dates: every way to read them. No calendar is ever turned into the other one.

  const MONTHS = ['january|jan|يناير|كانون الثاني|جانفي', 'february|feb|فبراير|شباط|فيفري', 'march|mar|مارس|اذار', 'april|apr|ابريل|نيسان|افريل', 'may|مايو|ايار|ماي', 'june|jun|يونيو|يونيه|حزيران|جوان', 'july|jul|يوليو|يوليه|تموز|جويليه', 'august|aug|اغسطس|اب|اوت', 'september|sept|sep|سبتمبر|ايلول', 'october|oct|اكتوبر|تشرين الاول', 'november|nov|نوفمبر|تشرين الثاني', 'december|dec|ديسمبر|كانون الاول']
  const HIJRI = ['محرم|muharram', 'صفر|safar', 'ربيع (?:ال)?اول|rabi (?:al )?awwal|rabi i', 'ربيع (?:ال)?(?:ثاني|اخر)|rabi (?:al )?thani|rabi ii', 'جماد[يه] (?:ال)?اول[يه]?|jumada (?:al )?(?:ula|awwal)|jumada i', 'جماد[يه] (?:ال)?(?:ثاني[هة]?|اخر[هة]?)|jumada (?:al )?(?:thani|akhirah)|jumada ii', 'رجب|rajab', 'شعبان|shaban', 'رمضان|ramadan', 'شوال|shawwal', 'ذو القعده|ذي القعده|dhu al qadah|dhul qadah', 'ذو الحجه|ذي الحجه|dhu al hijjah|dhul hijjah']
  const NAMED = [...HIJRI.map((forms, m) => ['h', m + 1, forms]), ...MONTHS.map((forms, m) => ['g', m + 1, forms])].map(([calendar, month, forms]) => [calendar, month, new RegExp(`(?:^| |\\d)(?:${forms})(?= |\\d|$)`)])
  /** A set such as {'g2026-04-03', 'g2026-03-04'}: g for our calendar, h for Hijri. Empty: this is no date. */
  function readDates(text) {
    const found = new Set(), t = latin(String(text)).replace(/[T ,]*\d{1,2}:\d{2}.*$/i, '').trim(), two = n => String(n).padStart(2, '0')
    const put = (year, month, day, calendar) => { const own = year >= 1300 && year <= 1500 ? 'h' : year >= 1800 && year <= 2200 ? 'g' : ''; if (own && (!calendar || own === calendar) && month >= 1 && month <= 12 && day >= 1 && day <= (own === 'h' ? 30 : 31)) found.add(`${own}${year}-${two(month)}-${two(day)}`) }
    const years = year => year.length > 2 ? [+year] : [1900 + +year, 2000 + +year, 1400 + +year]
    const said = /(?:هـ?|\ba\.?h\.?|(?<=\d ?)h)\.?$/i.test(t) ? 'h' : /م\.?$/.test(t) && /\d ?م\.?$/.test(t) ? 'g' : ''
    const numbers = t.replace(/(?:هـ?|م|\ba\.?h\.?|h)\.?$/i, '').trim(), triple = /^(\d{1,4})([-/. ]) ?(\d{1,2})\2 ?(\d{1,4})$/.exec(numbers)
    if (triple) {
      const [, x, , y, z] = triple
      if (x.length > 2) { put(+x, +y, +z, said); if (!found.size) put(+x, +z, +y, said) }
      else if (z.length === 2 || z.length === 4) for (const year of years(z)) { put(year, +y, +x, said); put(year, +x, +y, said) }
    } else if (/^\d{8}$/.test(numbers)) { put(+numbers.slice(0, 4), +numbers.slice(4, 6), +numbers.slice(6), said); put(+numbers.slice(4), +numbers.slice(2, 4), +numbers.slice(0, 2), said); put(+numbers.slice(4), +numbers.slice(0, 2), +numbers.slice(2, 4), said) }
    else if (/^\d{5}$/.test(numbers) && +numbers > 10000 && +numbers < 73000) { const day = new Date(Date.UTC(1899, 11, 30) + numbers * 86_400_000); put(day.getUTCFullYear(), day.getUTCMonth() + 1, day.getUTCDate()) } // the number behind a date in Excel
    else {
      const spoken = words(t), [calendar, month] = NAMED.find(([, , forms]) => forms.test(spoken)) ?? [], digits = spoken.match(/\d+/g) ?? []
      if (month && digits.length === 2) for (const [day, year] of [digits, [...digits].reverse()]) if (day.length <= 2 && year.length !== 3 && year.length !== 1) for (const one of years(year)) put(one, month, +day, calendar)
    }
    return found
  }
  function sameDate(a, b) {
    const x = readDates(a), y = readDates(b)
    if (!x.size || !y.size) return words(a) === words(b) ? true : null
    if ([...x].some(day => y.has(day))) return true
    return [...x].some(day => [...y].some(other => other[0] === day[0])) ? false : null // one is Hijri and the other is not
  }

  // ---- numbers that name something

  const code = text => latin(text).toUpperCase().replace(/[^\p{L}\p{N}]/gu, '')
  const sameCode = (a, b) => code(a) === code(b) || code(a).replace(/^0+/, '') === code(b).replace(/^0+/, '') && /[1-9A-Z]/.test(code(a))
  /** An IBAN holds the account number at its end. A bare number that is not in it can be another way to count, so nobody knows. */
  function sameIban(a, b) {
    const x = code(a), y = code(b), isIban = t => /^[A-Z]{2}\d{2}/.test(t)
    if (sameCode(a, b)) return true
    if (isIban(x) === isIban(y)) return false
    const [iban, bare] = isIban(x) ? [x, y] : [y, x], number = bare.replace(/^0+/, '')
    return iban.slice(2) === bare || (number.length > 5 && iban.endsWith(number)) ? true : null
  }
  const phones = text => latin(text).split(/[/,;|]| - |\bor\b|أو/).map(part => part.replace(/\D/g, '').replace(/^0+/, '')).filter(part => part.length > 6)
  function samePhone(a, b) {
    const x = phones(a), y = phones(b), ends = (one, other) => one.length >= other.length && one.endsWith(other)
    if (!x.length || !y.length) return sameCode(a, b)
    // 07700 900141 is +44 7700 900141. Without its country a number has to lose only its first zeros.
    return x.some(one => y.some(other => ends(one, other) && one.length - other.length < 4 || ends(other, one) && other.length - one.length < 4))
  }

  // ---- which columns belong together

  const NAMES = new Set(['name', 'name2', 'father', 'grandfather', 'family'])
  const PLACE = 'bank|branch|city|town|region|area|department|dept|section|division|job|position|project|country|district', PLACE_AR = 'بنك|مصرف|فرع|مدينه|منطقه|حي|قسم|اداره|وظيفه|مشروع|دوله'
  const isNameHead = text => new RegExp(`(?:^| )names?(?: |$)`).test(text) && !new RegExp(`(?:^| )(?:${PLACE}) names?(?: |$)|names? of (?:the )?(?:${PLACE})`).test(text)
    || /(?:^| )(?:ال)?(?:اسم|اسماء)(?: |$)/.test(text) && !new RegExp(`(?:^| )(?:ال)?اسم (?:ال)?(?:${PLACE_AR})`).test(text)
    || /^(?:customer|supplier|vendor|client|employee|beneficiary|payee|company|(?:ال)?(?:مورد|عميل|مستفيد|موظف|شركه))s?$/.test(text)
  // [what it means, how it is compared, the words in a heading]. The first one that fits counts.
  const MEANS = [
    ['notes', '', /\b(?:notes?|remarks?|comments?|signature|description|narration)\b|ملاحظ|توقيع|البيان|^بيان/], ['line', '', /^(?:#|m|م|ت|s ?n|sr|sl|sr no|sl no|s no|(?:ال)?(?:رقم )?(?:ال)?(?:مسلسل|تسلسل|تسلسلي))$/],
    ['birth', 'date', /birth|\bdob\b|ميلاد/], ['hired', 'date', /(?:join|hir|start|employ)\w* date|date (?:of )?(?:join|hir|start|employ)|تاريخ.*(?:تعيين|التحاق|مباشره)/], ['expiry', 'date', /expir|انتهاء|صلاحيه/], ['due date', 'date', /due date|date due|تاريخ (?:ال)?استحقاق/],
    ['invoice date', 'date', /(?:invoice|bill) date|date of (?:the )?invoice|تاريخ.*فاتور/], ['pay date', 'date', /(?:payment|value|transfer|pay) date|تاريخ.*(?:دفع|تحويل|صرف|سداد)/], ['date', 'date', /\bdate\b|تاريخ/],
    ['iban', 'iban', /\biban\b|ايبان/], ['vat number', 'number', /(?:vat|tax) (?:registration )?(?:no|number|id)\b|رقم.*ضريب/], ['cr number', 'number', /\bcr(?: no| number)?$|commercial reg|سجل.*تجاري/],
    ['staff number', 'number', /(?:employee|emp|staff|badge|personnel|payroll|worker) ?(?:no|nr|number|id|code|#)|رقم (?:ال)?موظف|رقم وظيفي|الرقم الوظيفي/], ['account', 'iban', /(?:account|acct?)(?: no| nr| number| #)?$|رقم.*حساب|^(?:ال)?حساب(?: (?:ال)?بنكي)?$/],
    ['identity', 'number', /iqama|national id|\bid(?: no| number| card)?$|identity|passport|هويه|اقامه|جواز/], ['customer number', 'number', /(?:customer|supplier|vendor|client) (?:no|number|id|code)|(?:رقم|رمز|كود) (?:ال)?(?:عميل|مورد)/],
    ['invoice', 'code', /(?:invoice|inv|bill) ?(?:no|nr|number|id|#|ref)|^invoices?$|رقم.*فاتور|^(?:ال)?فاتوره$/], ['order', 'code', /\b(?:order|po) ?(?:no|nr|number|id|#)|^(?:purchase )?order$|^p ?o$|رقم.*(?:طلب|امر)/], ['item', 'code', /(?:item|product|part|material|asset) (?:no|number|code|id)|\bsku\b|barcode|باركود|(?:رقم|رمز|كود) (?:ال)?(?:صنف|منتج|ماده)/], ['reference', 'code', /\bref(?:erence)?\b|مرجع/],
    ['vat', 'amount', /\bvat\b|\btax\b|ضريب/], ['net', 'amount', /\bnet\b|take home|صافي/], ['basic', 'amount', /\bbasic\b|اساسي/], ['housing', 'amount', /hous|accommodation|سكن/], ['transport', 'amount', /transport|travel allow|بدل.*نقل|مواصلات|^(?:ال)?نقل$/], ['food', 'amount', /\bfood\b|\bmeals?\b|طعام|اعاشه/],
    ['overtime', 'amount', /over ?time|اضافي/], ['deduction', 'amount', /deduct|خصم|خصوم|حسمي|استقطاع/], ['insurance', 'amount', /\bgosi\b|insurance|تامين/], ['advance', 'amount', /\badvance|\bloan|سلف|قرض/], ['bonus', 'amount', /bonus|incentive|commission|مكاف|حافز|عمول/], ['allowance', 'amount', /allowance|(?:^| )(?:ال)?بدل(?:ات)?(?: |$)/],
    ['debit', 'amount', /\bdebit|(?:^| )(?:ال)?مدين(?: |$)/], ['credit', 'amount', /\bcredit|دائن/], ['balance', 'amount', /balance|رصيد/], ['price', 'amount', /\bprice\b|سعر/], ['quantity', 'amount', /quantity|\bqty\b|كميه/], ['discount', 'amount', /discount/],
    ['gross', 'amount', /\bgross\b|\btotal\b|اجمالي|مجموع/], ['salary', 'amount', /salar|\bpay\b(?! grade)|\bwages?\b|راتب|رواتب|(?:^| )(?:ال)?اج(?:ر|ور)(?: |$)/], ['amount', 'amount', /amount|\bvalue\b|\bpaid\b|\bdue\b|مبلغ|قيمه|مستحق/],
    ['phone', 'phone', /phone|mobile|\btel\b|\bcell\b|whats|جوال|هاتف|موبايل|تليفون/], ['email', 'email', /e ?mail|بريد|ايميل/], ['branch', 'text', /branch|(?:^| )(?:ال)?فرع/], ['bank', 'text', /\bbank\b|بنك|مصرف/], ['town', 'town', /\bcity\b|\btown\b|مدينه/], ['region', 'town', /\bregion\b|\barea\b|منطقه/],
    ['department', 'text', /department|\bdept\b|section|division|قسم|اداره/], ['job', 'text', /\bjob\b|position|designation|occupation|profession|\btitle\b|وظيف|مهنه|مسمي|منصب/], ['nationality', 'text', /nationality|جنسيه/], ['country', 'text', /country|دوله/], ['gender', 'text', /gender|\bsex\b|^(?:ال)?(?:جنس|نوع)$/], ['status', 'text', /status|حاله/], ['project', 'text', /project|مشروع/], ['grade', 'text', /grade|درجه/],
  ]
  const BY_ROLE = { amount: 'amount', iban: 'iban', date: 'date', phone: 'phone', email: 'email', town: 'town', number: 'number', code: 'code' }
  const LOOSE = ['net', 'salary', 'gross', 'amount', 'basic', 'credit', 'debit'], GENERIC = ['amount', 'salary', 'net', 'gross'] // which one a mere "Amount" means, the likeliest first

  function columnsOf(list) {
    return list.head.map((text, c) => {
      const head = words(text), role = list.roles[c] ?? 'other', values = list.rows.slice(0, 2000).map(row => row[c] ?? '').filter(value => !isEmpty(value))
      const [meaning = '', by] = isNameHead(head) ? ['a name', ''] : MEANS.find(([, , forms]) => forms.test(head)) ?? []
      const share = test => values.filter(test).length / values.length
      const isNumbers = by && by !== 'text' && share(value => /\p{N}/u.test(value)) > 0.9 // a guessed name without letters is none
      if (list.skip?.has(c)) return null // the person said that it is something else
      if ((NAMES.has(role) && !isNumbers) || by === '' || !values.length || isCounting(values)) return null
      const usual = by ?? BY_ROLE[role]
      let kind = usual
      if (kind === 'amount' && share(readAmount) < 0.5 || kind === 'date' && share(value => readDates(value).size) < 0.5) kind = 'text'
      if (!kind) kind = share(value => readDates(value).size && !/^\d{5}$|^\d{8}$/.test(value)) > 0.9 ? 'date' : share(value => /@/.test(value)) > 0.9 ? 'email' : share(value => readAmount(value) && !/^0\d|^\d{9,}$/.test(latin(value))) > 0.9 ? 'amount' : 'text'
      return { c, head, role, meaning, kind, values }
    }).filter(Boolean)
  }
  /** 1, 2, 3 … beside the rows says nothing about them. */
  const isCounting = values => values.length > 2 && +latin(values[0]) < 3 && values.every((value, i) => /^\d+$/.test(latin(value)) && (!i || +latin(value) > +latin(values[i - 1]))) && +latin(values.at(-1)) <= values.length * 1.5 + 2
  const key = (kind, value) => kind === 'amount' ? String(readAmount(value)?.value ?? '') : kind === 'date' ? [...readDates(value)][0] ?? '' : kind === 'phone' ? phones(value)[0]?.slice(-8) ?? '' : code(value).replace(/^0+/, '')
  /** How much of one column stands in the other one too, 0 to 1. */
  function overlap(x, y) {
    const all = new Set(y.values.map(value => key(y.kind, value)).filter(Boolean)), mine = x.values.map(value => key(x.kind, value)).filter(Boolean)
    return mine.filter(value => all.has(value)).length / Math.max(1, Math.min(mine.length, y.values.length))
  }

  /** The columns of both lists that say the same thing: [{ a: 3, b: 5, kind: 'amount' }] */
  function tie(listA, listB) {
    const left = columnsOf(listA), right = columnsOf(listB), ties = []
    // The day of an invoice and the day of its payment always differ, so a mere "Date" is only compared if the person asks for it.
    const mere = one => one.kind === 'date' && (one.meaning === 'date' || !one.meaning)
    for (const side of [left, right]) side.splice(0, side.length, ...side.filter(one => !mere(one)))
    const join = (x, y, kind = x.kind === y.kind ? x.kind : 'text') => { ties.push({ a: x.c, b: y.c, kind }); left.splice(left.indexOf(x), 1); right.splice(right.indexOf(y), 1) }
    const each = test => { for (const x of [...left]) { const y = right.find(other => test(x, other)); if (y) join(x, y) } }
    each((x, y) => x.head && x.head === y.head)
    each((x, y) => x.meaning && x.meaning === y.meaning)
    for (const x of [...left]) { const y = right.find(other => x.kind === 'iban' && other.kind === 'iban'); if (y) join(x, y) }
    // "Amount" at the bank and "Net salary" in the payroll: the column that holds most of the same values, then the likeliest one
    const loose = (x, y) => x.kind === 'amount' && y.kind === 'amount' && (GENERIC.includes(x.meaning) || !x.meaning) && (LOOSE.includes(y.meaning) || !y.meaning)
    // basic and net salary are two things, unless the same values stand in both columns
    const apart = ({ x, y, same }) => [x, y].every(({ meaning, head }) => meaning && !['amount', 'salary'].includes(meaning) && !/total|اجمالي|مجموع/.test(head)) && same < .3
    const rank = one => { const at = LOOSE.indexOf(one.meaning); return at < 0 ? 9 : at }
    const best = left.flatMap(x => right.filter(y => loose(x, y) || loose(y, x)).map(y => ({ x, y, same: overlap(x, y), rank: rank(x) + rank(y) }))).filter(pair => !apart(pair))
      .sort((p, q) => Math.round((q.same - p.same) * 10) || p.rank - q.rank)[0]
    if (best) join(best.x, best.y)
    // the same role: a staff number and an account number are both numbers, so they have to share something
    each((x, y) => x.role === y.role && BY_ROLE[x.role] && (!x.meaning || !y.meaning) && (['phone', 'email', 'town'].includes(x.role) || overlap(x, y) > 0.05))
    return ties.sort((x, y) => x.a - y.a)
  }

  // ---- the differences of one pair of rows

  const inTwoScripts = (a, b) => { const arabic = text => /\p{Script=Arabic}/u.test(text); return arabic(a) !== arabic(b) && /\p{L}/u.test(a) && /\p{L}/u.test(b) }
  /** Without the engine: the same words are the same, two scripts cannot be known. */
  const byWords = (kind, a, b) => words(a) === words(b) ? true : inTwoScripts(a, b) ? null : false
  const same = (kind, a, b, equal) => kind === 'date' ? sameDate(a, b) : kind === 'iban' ? sameIban(a, b) : kind === 'phone' ? samePhone(a, b) : kind === 'number' || kind === 'code' ? sameCode(a, b)
    : kind === 'email' ? latin(a).toLowerCase() === latin(b).toLowerCase() : words(a) === words(b) || equal(kind, a, b)

  /** [{ tie, a: '5,000', b: '5,500', what: 'other' | 'missing-a' | 'missing-b', by: 500 }]. by: how much more stands in list B. */
  function differences(rowA, rowB, ties, equal = byWords) {
    const found = []
    for (const one of ties) {
      const a = (rowA[one.a] ?? '').trim(), b = (rowB[one.b] ?? '').trim(), noA = isEmpty(a), noB = isEmpty(b)
      if (noA && noB) continue
      const x = one.kind === 'amount' ? readAmount(a) : null, y = one.kind === 'amount' ? readAmount(b) : null
      if (noA || noB) { if ((noA ? y : x)?.value !== 0) found.push({ tie: one, a, b, what: noA ? 'missing-a' : 'missing-b' }); continue } // nothing and 0.00 are the same amount
      if (x && y) {
        const by = Math.round((y.value - x.value) * 1000) / 1000, otherMoney = x.code && y.code && x.code !== y.code
        if (by || otherMoney) found.push({ tie: one, a, b, what: 'other', ...(!otherMoney && { by }) })
      } else if (same(one.kind === 'amount' ? 'text' : one.kind, a, b, equal) === false) found.push({ tie: one, a, b, what: 'other' })
    }
    return found
  }

  const known = new Map(), nameOf = (kind, a, b) => `${kind}\n${a}\n${b}`
  /**
   * For all pairs at once: Map from the place of a pair in `pairs` to its differences, only for pairs that have some. takes says which
   * pairs count (those that are the same). ask is the door to the engine; it is asked once, for all towns and texts together.
   */
  async function differsOf(pairs, listA, listB, ties, ask, takes = () => true) {
    const open = new Map(), result = new Map()
    if (!ties.length) return result
    const rows = pairs.map((pair, i) => [pair, i]).filter(([pair]) => takes(pair))
    if (known.size > 200_000) known.clear()
    for (const [pair] of rows) differences(listA.rows[pair.a], listB.rows[pair.b], ties, (kind, a, b) => { const name = nameOf(kind, a, b); if (!known.has(name)) open.set(name, [kind === 'town' ? 'town' : 'text', a, b]); return null })
    let answers = []
    if (open.size && ask) try { answers = (await ask({ op: 'equal', pairs: [...open.values()] })).equal ?? [] } catch (error) { console.warn(error) }
    let i = 0; for (const [name, [kind, a, b]] of open) { const answer = answers[i++]; known.set(name, answer === undefined ? byWords(kind, a, b) : answer) }
    for (const [pair, i] of rows) { const found = differences(listA.rows[pair.a], listB.rows[pair.b], ties, (kind, a, b) => known.get(nameOf(kind, a, b))); if (found.length) result.set(i, found) }
    return result
  }

  /** The columns whose cells become real numbers in Excel. A phone or staff number stays a text, whatever it looks like. */
  const amountColumns = list => new Set(columnsOf(list).filter(({ kind, meaning, role }) => kind === 'amount' && (meaning || role === 'amount')).map(({ c }) => c))

  return { tie, differences, differsOf, readAmount, readDates, amountColumns }
})()
