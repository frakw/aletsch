// The first look at LINE on an iPad, from a Mac with Xcode: brings LINE to the front, tells the
// shape of what it shows (never the words), takes one picture, and moves the open chat a little
// one way and back. Nothing else: no tap, no key, no chat is opened. `check.sh` holds this file
// to that.

import XCTest

@MainActor
final class Look: XCTestCase {
    private var covered = false

    override func setUp() async throws {
        continueAfterFailure = false
    }

    func testLook() throws {
        // Left to itself, XCTest presses a button of an alert that lies over the app. Saying
        // that it was dealt with keeps it from that; the run ends then.
        _ = addUIInterruptionMonitor(withDescription: "anything over LINE") { [weak self] _ in
            MainActor.assumeIsolated { self?.covered = true }
            return true
        }

        let line = XCUIApplication(bundleIdentifier: "jp.naver.line")
        line.activate()
        guard line.wait(for: .runningForeground, timeout: 15) else {
            return stop("LINE did not come to the front: is it installed, is the iPad unlocked?")
        }
        Thread.sleep(forTimeInterval: 2)

        var told = "iPad runner, first look\n"
        let device = UIDevice.current
        told += "system \(device.systemVersion), "
            + "\(UIDevice.current.userInterfaceIdiom == .pad ? "iPad" : "not an iPad")\n"

        var began = Date()
        guard let before = try? line.snapshot() else {
            return stop("the tree of LINE could not be read")
        }
        told += "tree read in \(Int(Date().timeIntervalSince(began) * 1000)) ms\n"
        began = Date()
        let picture = line.screenshot()
        told += "picture taken in \(Int(Date().timeIntervalSince(began) * 1000)) ms, "
            + "\(Int(picture.image.size.width * picture.image.scale))x"
            + "\(Int(picture.image.size.height * picture.image.scale)), scale \(picture.image.scale)\n"
        told += Shape.outline(before)

        let shot = XCTAttachment(screenshot: picture, quality: .original)
        shot.name = "picture"
        shot.lifetime = .keepAlways
        add(shot)

        if let list = Shape.chatInView(before) {
            told += "\nopen chat: list at \(Shape.place(list.frame))\n"
            let step = (list.frame.height / 4).rounded()
            var last: XCUIElementSnapshot = list
            for (name, distance) in [("one way", step), ("the other way", -step)] {
                guard !covered, line.state == .runningForeground else { break }
                let app = line.frame
                line.coordinate(withNormalizedOffset: .zero)
                    .withOffset(CGVector(dx: list.frame.midX - app.minX, dy: list.frame.midY - app.minY))
                    .scroll(byDeltaX: 0, deltaY: distance)
                Thread.sleep(forTimeInterval: 1)
                guard let whole = try? line.snapshot(), let now = Shape.chatInView(whole) else {
                    told += "moved \(name) by \(Int(distance)): the chat was not found again\n"
                    break
                }
                let moved = Shape.moved(from: last, to: now)
                told += "moved \(name): asked \(Int(distance)), rows went down by "
                    + (moved.map { "\(Int($0.by)) (told by \($0.rows) rows)" } ?? "an unknown distance")
                    + "\n"
                last = now
            }
        } else {
            told += "\nno open chat seen (a list with a field to write in under it): nothing was moved\n"
        }
        if covered { told += "something came over LINE: the run stopped there\n" }

        let text = XCTAttachment(string: told)
        text.name = "shape"
        text.lifetime = .keepAlways
        add(text)
    }

    private func stop(_ why: String) {
        XCTFail(why)
    }
}

/// What a tree looks like without what it says.
@MainActor
enum Shape {
    static let lists: Set<XCUIElement.ElementType> = [.table, .collectionView, .scrollView]

    static func outline(_ root: XCUIElementSnapshot) -> String {
        var lines: [String] = []
        var count: [String: Int] = [:]
        func walk(_ node: XCUIElementSnapshot, _ depth: Int) {
            let kind = name(node.elementType)
            count[kind, default: 0] += 1
            if lines.count < 3000 {
                var line = String(repeating: " ", count: depth) + "\(kind) \(place(node.frame))"
                for (what, text) in [
                    ("label", node.label), ("title", node.title), ("id", node.identifier),
                    ("value", node.value.map { "\($0)" } ?? ""),
                ] where !text.isEmpty {
                    line += " \(what)=\(masked(text))"
                }
                lines.append(line)
            }
            for child in node.children { walk(child, depth + 1) }
        }
        walk(root, 0)
        let sums = count.sorted { $0.key < $1.key }.map { "\($0.key) \($0.value)" }
        return "elements: \(sums.joined(separator: ", "))\n" + lines.joined(separator: "\n") + "\n"
    }

    /// The length of a text, how many lines it has, and what kind of signs are in it.
    static func masked(_ text: String) -> String {
        var kinds: [String] = []
        let signs = text.unicodeScalars
        if signs.contains(where: { (0x4E00...0x9FFF).contains($0.value) }) { kinds.append("han") }
        if signs.contains(where: { $0.isASCII && $0.properties.isAlphabetic }) { kinds.append("latin") }
        if signs.contains(where: { ("0"..."9").contains($0) }) { kinds.append("digits") }
        let clock = text.range(of: #"\d{1,2}:\d{2}"#, options: .regularExpression) != nil
        if clock { kinds.append("clock") }
        let rows = text.split(separator: "\n", omittingEmptySubsequences: false).count
        return "\(text.count)" + (rows > 1 ? "/\(rows) lines" : "")
            + (kinds.isEmpty ? "" : "(\(kinds.joined(separator: "+")))")
    }

    static func place(_ frame: CGRect) -> String {
        guard !frame.isInfinite, !frame.isNull else { return "nowhere" }
        return "\(Int(frame.minX)),\(Int(frame.minY)) \(Int(frame.width))x\(Int(frame.height))"
    }

    /// The list of the open chat: the largest list with a field to write in right under it, in
    /// the same column. The list of chats beside it has a search field over it, not under it.
    static func chatInView(_ root: XCUIElementSnapshot) -> XCUIElementSnapshot? {
        let all = flat(root)
        let fields = all.filter { [.textView, .textField].contains($0.elementType) }.map(\.frame)
        return all.filter { node in
            let list = node.frame
            return lists.contains(node.elementType) && list.width > 200 && list.height > 200
                && fields.contains { field in
                    field.midX > list.minX && field.midX < list.maxX
                        && field.midY > list.midY && field.width > list.width * 0.3
                        && field.height < list.height * 0.5
                }
        }
        .max { $0.frame.width * $0.frame.height < $1.frame.width * $1.frame.height }
    }

    /// How far down the rows went between two looks, by the texts that stand once in both.
    static func moved(from: XCUIElementSnapshot, to: XCUIElementSnapshot) -> (by: CGFloat, rows: Int)? {
        let (old, new) = (once(from), once(to))
        let steps = old.compactMap { text, y in new[text].map { $0 - y } }.sorted()
        return steps.isEmpty ? nil : (steps[steps.count / 2], steps.count)
    }

    private static func once(_ list: XCUIElementSnapshot) -> [String: CGFloat] {
        var seen: [String: [CGFloat]] = [:]
        for node in flat(list) where !node.label.isEmpty { seen[node.label, default: []].append(node.frame.minY) }
        return seen.compactMapValues { $0.count == 1 ? $0[0] : nil }
    }

    private static func flat(_ node: XCUIElementSnapshot) -> [XCUIElementSnapshot] {
        [node] + node.children.flatMap(flat)
    }

    private static func name(_ type: XCUIElement.ElementType) -> String {
        switch type {
        case .application: "application"
        case .window: "window"
        case .other: "other"
        case .table: "table"
        case .collectionView: "collection"
        case .scrollView: "scroll"
        case .cell: "cell"
        case .staticText: "text"
        case .button: "button"
        case .image: "image"
        case .textView: "text view"
        case .textField: "text field"
        case .searchField: "search field"
        case .link: "link"
        case .navigationBar: "navigation bar"
        case .tabBar: "tab bar"
        case .toolbar: "toolbar"
        case .webView: "web"
        case .keyboard: "keyboard"
        case .alert: "alert"
        default: "type \(type.rawValue)"
        }
    }
}
