// Safari's engine without a window, for browser.mjs. One line of JSON comes in for each wish, one goes out: {"id":1,"value":...} or {"id":1,"error":"..."}.
// Every page has its own empty memory, and nothing of it stays on the disk. A file is chosen through the panel, as a person does it.
import WebKit
import AppKit
setbuf(stdout, nil)
let app = NSApplication.shared; app.setActivationPolicy(.prohibited)
func say(_ id: Int, _ value: Any?, _ error: String? = nil) {
  let d = try! JSONSerialization.data(withJSONObject: error == nil ? ["id": id, "value": value ?? NSNull()] : ["id": id, "error": error!])
  print(String(data: d, encoding: .utf8)!)
}
final class Page: NSObject, WKNavigationDelegate, WKUIDelegate {
  let web: WKWebView, win: NSWindow
  var loading: Int?, files: [URL] = []
  init(_ w: Double, _ h: Double, _ dark: Bool) {
    let config = WKWebViewConfiguration(); config.websiteDataStore = .nonPersistent()
    // the system slows hidden pages down, on the Macs of GitHub more than ten times
    if #available(macOS 14.0, *) { config.preferences.inactiveSchedulingPolicy = .none }
    web = WKWebView(frame: NSRect(x: 0, y: 0, width: w, height: h), configuration: config)
    win = NSWindow(contentRect: web.frame, styleMask: [.borderless], backing: .buffered, defer: false); win.contentView = web
    win.appearance = NSAppearance(named: dark ? .darkAqua : .aqua)
    super.init(); web.navigationDelegate = self; web.uiDelegate = self
  }
  func done(_ error: Error?) { if let id = loading { loading = nil; say(id, true, error.map { "\($0)" }) } }
  func webView(_ v: WKWebView, didFinish n: WKNavigation!) { done(nil) }
  func webView(_ v: WKWebView, didFail n: WKNavigation!, withError e: Error) { done(e) }
  func webView(_ v: WKWebView, didFailProvisionalNavigation n: WKNavigation!, withError e: Error) { done(e) }
  func webView(_ v: WKWebView, runOpenPanelWith p: WKOpenPanelParameters, initiatedByFrame f: WKFrameInfo, completionHandler h: @escaping ([URL]?) -> Void) { let given = files; files = []; h(given) }
}
var pages: [Int: Page] = [:]
func work(_ m: [String: Any]) {
  let id = m["id"] as! Int, text = { (k: String) in m[k] as? String ?? "" }, n = { (k: String) in (m[k] as? NSNumber)?.doubleValue ?? 0 }
  if text("do") == "version" { return say(id, "Safari's engine of macOS " + ProcessInfo.processInfo.operatingSystemVersionString) }
  let at = m["page"] as? Int ?? 0
  if text("do") == "page" { pages[at] = Page(n("w"), n("h"), m["dark"] as? Bool ?? false); return say(id, true) }
  guard let p = pages[at] else { return say(id, nil, "no such page") }
  switch text("do") {
  case "go":
    p.loading = id; let u = URL(string: text("url"))!
    if u.isFileURL { p.web.loadFileURL(u, allowingReadAccessTo: u.deletingLastPathComponent()) } else { p.web.load(URLRequest(url: u)) }
  case "js": p.web.callAsyncJavaScript(text("code"), arguments: [:], in: nil, in: .page) { r in
    switch r { case .success(let v): say(id, v); case .failure(let e): say(id, nil, ((e as NSError).userInfo["WKJavaScriptExceptionMessage"] as? String) ?? "\(e)") } }
  case "file":
    p.files = (m["files"] as? [String] ?? []).map { URL(fileURLWithPath: $0) }
    p.web.evaluateJavaScript(text("code") + ";1") { _, e in
      var tries = 0
      func look() { if p.files.isEmpty { say(id, true) } else if tries > 100 { say(id, nil, "the panel did not open") } else { tries += 1; DispatchQueue.main.asyncAfter(deadline: .now() + 0.03) { look() } } }
      if let e = e { say(id, nil, "\(e)") } else { look() } }
  case "size": p.win.setContentSize(NSSize(width: n("w"), height: n("h"))); p.web.frame = NSRect(x: 0, y: 0, width: n("w"), height: n("h"))
    // a slow computer needs its time until the page knows its new width
    var tries = 0
    func arrived() { p.web.evaluateJavaScript("innerWidth") { v, _ in
      if (v as? NSNumber)?.doubleValue == n("w") || tries > 200 { DispatchQueue.main.asyncAfter(deadline: .now() + 0.1) { say(id, true) } } else { tries += 1; DispatchQueue.main.asyncAfter(deadline: .now() + 0.05) { arrived() } } } }
    arrived()
  case "picture": p.web.takeSnapshot(with: nil) { img, e in
    if let t = img?.tiffRepresentation, let b = NSBitmapImageRep(data: t), let d = b.representation(using: .png, properties: [:]) { say(id, d.base64EncodedString()) } else { say(id, nil, "\(String(describing: e))") } }
  case "close": pages[at] = nil; say(id, true)
  default: say(id, nil, "unknown wish")
  }
}
Thread.detachNewThread {
  while let line = readLine() { if let m = try? JSONSerialization.jsonObject(with: Data(line.utf8)) as? [String: Any] { DispatchQueue.main.async { work(m) } } }
  exit(0)
}
app.run()
