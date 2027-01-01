// The first look at LINE on an iPad, from a Mac with Xcode: brings LINE to the front, tells the
// shape of what it shows (never the words), takes one picture, and moves the open chat a little
// one way and back with a finger that drags. Nothing else: no tap, no key, no chat is opened. `check.sh` holds this file
// to that.

import XCTest

@MainActor
final class Look: XCTestCase {
    var covered = false
    /// The part of the screen the open chat took at the last look.
    var column: CGRect?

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
            var last = list.rows
            for (name, distance) in [("up", 100), ("up", 300), ("up", 500), ("up", 700), ("up", 700), ("down", -300), ("down", -700)] as [(String, CGFloat)] {
                guard !covered, line.state == .runningForeground else { break }
                let app = line.frame
                let start = Date()
                drag(in: line, list.frame, by: distance)
                let spent = Int(Date().timeIntervalSince(start) * 1000)
                Thread.sleep(forTimeInterval: 0.3)
                guard let whole = try? line.snapshot(), let now = Shape.chatInView(whole) else {
                    told += "moved \(name) by \(Int(distance)): the chat was not found again\n"
                    break
                }
                let moved = Shape.moved(from: last, to: now.rows)
                told += "moved \(name) in \(spent) ms, looked after \(Int(Date().timeIntervalSince(start) * 1000)): asked \(Int(distance)), rows went down by "
                    + (moved.map { "\(Int($0.by)) (told by \($0.rows) rows)" } ?? "an unknown distance")
                    + "\n"
                told += "  words standing once in both \(Shape.common(last, now.rows)), rows told \(now.rows.count), from \(Int(now.rows.map(\.frame.minY).min() ?? 0)) to \(Int(now.rows.map(\.frame.maxY).max() ?? 0))\n"
                last = now.rows
            }
        } else {
            told += "\nno open chat seen: nothing was moved\n"
        }
        if covered { told += "something came over LINE: the run stopped there\n" }

        let text = XCTAttachment(string: told)
        text.name = "shape"
        text.lifetime = .keepAlways
        add(text)
    }

    /// Moves the chat as a finger does: down and off at once, slowly, and held still at the end
    /// so that the list does not glide on (unless it is thrown). The only touch there is, and never one in place.
    func drag(in line: XCUIApplication, _ list: CGRect, by distance: CGFloat, thrown: Bool = false) {
        guard abs(distance) >= 50, abs(distance) < list.height - 100 else { return }
        // The place is told by the home screen, not by LINE: before and after each touch XCTest
        // waits until the app that is named has nothing left to do, which takes LINE seconds.
        // The finger still comes down on what is seen there, and that is LINE.
        guard line.state == .runningForeground else { return }
        let screen = XCUIApplication(bundleIdentifier: "com.apple.springboard")
        let app = CGRect.zero
        let from = distance > 0 ? list.minY + 60 : list.maxY - 60
        let point = { (y: CGFloat) in
            screen.coordinate(withNormalizedOffset: .zero)
                .withOffset(CGVector(dx: list.midX - app.minX, dy: y - app.minY))
        }
        point(from).press(forDuration: 0, thenDragTo: point(from + distance),
                          withVelocity: XCUIGestureVelocity(thrown ? 5000 : 1500), thenHoldForDuration: thrown ? 0 : 0.25)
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

    /// The rows of the open chat and the part of the screen they stand in: the cells of a
    /// collection, right of the list of chats where that is there (its rows stand in a table).
    static func chatInView(_ root: XCUIElementSnapshot) -> (rows: [XCUIElementSnapshot], frame: CGRect, list: XCUIElementSnapshot)? {
        var best: [XCUIElementSnapshot] = []
        var whole = root
        for list in flat(root) where list.elementType == .collectionView {
            let cells = flat(list).filter { $0.elementType == .cell && $0.frame.width > 250 }
            if cells.count > best.count { (best, whole) = (cells, list) }
        }
        guard let first = best.first else { return nil }
        let column = CGRect(x: first.frame.minX, y: root.frame.minY + 90,
                            width: first.frame.width, height: root.frame.height - 170)
        return (best, column, whole)
    }

    /// How far down the rows went between two looks, by the texts that stand once in both.
    static func moved(from: [XCUIElementSnapshot], to: [XCUIElementSnapshot]) -> (by: CGFloat, rows: Int)? {
        let (old, new) = (once(from), once(to))
        let steps = old.compactMap { text, y in new[text].map { $0 - y } }.sorted()
        return steps.isEmpty ? nil : (steps[steps.count / 2], steps.count)
    }

    static func common(_ a: [XCUIElementSnapshot], _ b: [XCUIElementSnapshot]) -> Int {
        let (old, new) = (once(a), once(b))
        return old.keys.filter { new[$0] != nil }.count
    }

    private static func once(_ rows: [XCUIElementSnapshot]) -> [String: CGFloat] {
        var seen: [String: [CGFloat]] = [:]
        for row in rows {
            let words = flat(row).map(\.label).filter { !$0.isEmpty }.joined(separator: "|")
            if !words.isEmpty { seen[words, default: []].append(row.frame.minY) }
        }
        return seen.compactMapValues { $0.count == 1 ? $0[0] : nil }
    }

    static func flat(_ node: XCUIElementSnapshot) -> [XCUIElementSnapshot] {
        [node] + node.children.flatMap(flat)
    }

    static func name(_ type: XCUIElement.ElementType) -> String {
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
