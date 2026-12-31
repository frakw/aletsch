// Reads the open chat from where it stands back to its beginning: a look, a drag, a look. What
// each look told is kept as it is, for a program on the Mac to join; it holds the words of the
// chat, so the result stays on the Mac it was read from. Like `Look`, it only reads and drags.

import XCTest

extension Look {
    func testWhole() throws {
        _ = addUIInterruptionMonitor(withDescription: "anything over LINE") { [weak self] _ in
            MainActor.assumeIsolated { self?.covered = true }
            return true
        }
        let line = XCUIApplication(bundleIdentifier: "jp.naver.line")
        line.activate()
        guard line.wait(for: .runningForeground, timeout: 15) else { return XCTFail("LINE did not come to the front") }
        Thread.sleep(forTimeInterval: 1)
        let limit = Double(ProcessInfo.processInfo.environment["LOOK_MINUTES"] ?? "") ?? 3
        var began = Date()
        var looks: [[String: Any]] = []
        var way: [[String: Any]] = []
        var last: [String] = []
        var title = ""
        var known: Set<String> = []
        var back = 0
        var backs = 0
        var still = 0
        var ended = "time"
        var to = 0
        // To the newest message first.
        while to < 400 {
            guard let whole = try? line.snapshot(), let chat = Shape.chatInView(whole) else { break }
            let rows = chat.rows.map(Shape.row)
            let now = rows.map(Shape.same)
            still = now == last ? still + 1 : 0
            way.append(["rows": rows])
            if way.count > 12 { way.removeFirst() }
            if still >= 2 { break }
            last = now
            to += 1
            drag(in: line, chat.frame, by: -800, thrown: true)
        }
        // The time allowed is for reading.
        began = Date()
        still = 0
        last = []
        while Date().timeIntervalSince(began) < limit * 60 {
            guard !covered, line.state == .runningForeground else { ended = "left"; break }
            let start = Date()
            guard let whole = try? line.snapshot(), let chat = Shape.chatInView(whole) else { ended = "left"; break }
            let read = Date()
            title = Shape.title(whole, chat.frame)
            let rows = chat.rows.map(Shape.row)
            let now = rows.map(Shape.same)
            // Nothing in common with the look before: it went too far, so back until there is.
            let words = Set(rows.map(Shape.words).filter { !$0.isEmpty })
            if !known.isEmpty, known.isDisjoint(with: words), back < 8 {
                back += 1
                backs += 1
                drag(in: line, chat.frame, by: -300)
                continue
            }
            back = 0
            known = words
            still = now == last ? still + 1 : 0
            last = now
            if still >= 4 { ended = "beginning"; break }
            drag(in: line, chat.frame, by: 450)
            looks.append(["rows": rows, "read": read.timeIntervalSince(start), "drag": Date().timeIntervalSince(read)])
        }
        let out: [String: Any] = ["ended": ended, "to_newest": to, "seconds": Date().timeIntervalSince(began), "looks": looks, "way": way, "title": title, "backs": backs]
        let kept = XCTAttachment(data: try JSONSerialization.data(withJSONObject: out), uniformTypeIdentifier: "public.json")
        kept.name = "looks"
        kept.lifetime = .keepAlways
        add(kept)
    }
}

extension Shape {
    /// The words at the top of the chat's column.
    static func title(_ root: XCUIElementSnapshot, _ list: CGRect) -> String {
        var found = ""
        func walk(_ node: XCUIElementSnapshot) {
            if found.isEmpty, node.elementType == .staticText, !node.label.isEmpty, node.frame.width > 0,
               node.frame.minX >= list.minX, node.frame.minY >= 36, node.frame.maxY <= list.minY { found = node.label }
            node.children.forEach(walk)
        }
        walk(root)
        return found
    }

    /// What two looks at the same row have in common: the place to a point, and the words.
    static func same(_ row: [String: Any]) -> String {
        "\(Int(((row["top"] as? Double) ?? 0).rounded())) " + words(row)
    }

    static func words(_ row: [String: Any]) -> String {
        (row["parts"] as? [[String: Any]] ?? []).map { $0["label"] as? String ?? "" }.joined(separator: "|")
    }

    /// All that is told of one row, flat: kind, place, label, value, id.
    static func row(_ cell: XCUIElementSnapshot) -> [String: Any] {
        var parts: [[String: Any]] = []
        func walk(_ node: XCUIElementSnapshot, _ depth: Int) {
            let value = node.value.map { "\($0)" } ?? ""
            if !node.label.isEmpty || !value.isEmpty || !node.identifier.isEmpty {
                parts.append(["kind": name(node.elementType), "depth": depth, "label": node.label, "value": value, "id": node.identifier,
                              "at": [node.frame.minX, node.frame.minY, node.frame.width, node.frame.height].map { $0.isFinite ? Double($0) : -1 }])
            }
            for child in node.children { walk(child, depth + 1) }
        }
        walk(cell, 0)
        return ["top": Double(cell.frame.minY), "height": Double(cell.frame.height), "parts": parts]
    }
}
