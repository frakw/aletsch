// Stays on the iPad while a Mac reads the open chat: the Mac asks for a look or a drag over the
// cable, one at a time, and gets what LINE tells of the chat. Like `Look`, it only reads and
// drags. It listens on the iPad itself alone (nothing on a network can reach it), to one caller,
// who has to say the word that was made up for this run.

import XCTest

extension Look {
    func testServe() throws {
        let given = ProcessInfo.processInfo.environment
        guard let port = UInt16(given["LOOK_PORT"] ?? ""), let key = given["LOOK_KEY"], key.count >= 16 else {
            throw XCTSkip("only a Mac that reads a chat starts this")
        }
        _ = addUIInterruptionMonitor(withDescription: "anything over LINE") { [weak self] _ in
            MainActor.assumeIsolated { self?.covered = true }
            return true
        }
        let line = XCUIApplication(bundleIdentifier: "jp.naver.line")
        line.activate()
        let there = line.wait(for: .runningForeground, timeout: 15)
        guard let wire = Wire(port: port) else { return XCTFail("nothing can be listened to") }
        guard wire.line() == key else { return XCTFail("somebody else called") }
        let quick = Rest.skipped()
        wire.answer(["hello": 1, "quick": quick, "front": there, "screen": Shape.four(XCUIApplication(bundleIdentifier: "com.apple.springboard").frame)])
        while let asked = wire.line() {
            let words = asked.split(separator: " ")
            switch words.first {
            case "look":
                wire.answer(look(at: line))
            case "drag":
                guard words.count == 3, let by = Double(words[1]), let list = column else {
                    wire.answer(["error": "no chat to drag"])
                    continue
                }
                drag(in: line, list, by: CGFloat(by), thrown: words[2] == "thrown")
                wire.answer(["front": !covered && line.state == .runningForeground])
            case "picture":
                // A strip of the chat: LINE draws the days between the messages, and tells
                // nobody what they are.
                let four = words.dropFirst().compactMap { Double($0) }
                guard four.count == 4, !covered, line.state == .runningForeground,
                      let strip = strip(of: line, CGRect(x: four[0], y: four[1], width: four[2], height: four[3]))
                else {
                    wire.answer(["png": ""])
                    continue
                }
                wire.answer(["png": strip.base64EncodedString()])
            default:
                return
            }
        }
    }

    private func strip(of line: XCUIApplication, _ part: CGRect) -> Data? {
        let image = line.screenshot().image
        guard let whole = image.cgImage, image.size.width > 0 else { return nil }
        let scale = CGFloat(whole.width) / image.size.width
        let dots = CGRect(x: part.minX * scale, y: part.minY * scale, width: part.width * scale, height: part.height * scale)
        return whole.cropping(to: dots.integral).flatMap { UIImage(cgImage: $0).pngData() }
    }

    private func look(at line: XCUIApplication) -> [String: Any] {
        guard !covered, line.state == .runningForeground else { return ["front": false] }
        guard let whole = try? line.snapshot() else { return ["front": true, "error": "the tree of LINE could not be read"] }
        var told: [String: Any] = ["front": true, "app": Shape.four(whole.frame)]
        guard let chat = Shape.chatInView(whole) else { return told }
        column = chat.frame
        told["list"] = Shape.four(chat.frame)
        told["above"] = Shape.above(whole, chat.frame, without: chat.list)
        told["rows"] = Shape.rows(chat.list)
        return told
    }
}

extension Shape {
    static func four(_ frame: CGRect) -> [Double] {
        [frame.minX, frame.minY, frame.width, frame.height].map { $0.isFinite ? Double($0) : -1 }
    }

    /// The texts over the chat's column, from the top down: its title is one of them.
    static func above(_ root: XCUIElementSnapshot, _ list: CGRect, without rows: XCUIElementSnapshot) -> [[String: Any]] {
        func rest(_ node: XCUIElementSnapshot) -> [XCUIElementSnapshot] {
            node === rows ? [] : [node] + node.children.flatMap(rest)
        }
        return rest(root).filter {
            !$0.label.isEmpty && [.staticText, .button, .navigationBar, .other].contains($0.elementType) && $0.frame.width > 0
                && $0.frame.minX >= list.minX - 1 && $0.frame.minY >= 20 && $0.frame.maxY <= list.minY + 1
        }.map(part(0))
    }

    /// What the list holds, each cell and each thing between them (a day) as a row.
    static func rows(_ list: XCUIElementSnapshot) -> [[String: Any]] {
        var found: [[String: Any]] = []
        func walk(_ node: XCUIElementSnapshot) {
            let inside = flat(node)
            if node.elementType != .cell, inside.contains(where: { $0.elementType == .cell }) {
                return node.children.forEach(walk)
            }
            var parts: [[String: Any]] = []
            func take(_ node: XCUIElementSnapshot, _ depth: Int) {
                if !node.label.isEmpty || !node.identifier.isEmpty || node.value.map({ "\($0)" }) ?? "" != "" {
                    parts.append(part(depth)(node))
                }
                node.children.forEach { take($0, depth + 1) }
            }
            take(node, 0)
            // (The bar that tells how far the list is scrolled is as high as the list.)
            if node.elementType == .cell || !parts.isEmpty && node.frame.height < list.frame.height / 2 {
                found.append(["cell": node.elementType == .cell, "at": four(node.frame), "parts": parts])
            }
        }
        list.children.forEach(walk)
        return found
    }

    private static func part(_ depth: Int) -> (XCUIElementSnapshot) -> [String: Any] {
        { ["kind": name($0.elementType), "depth": depth, "label": $0.label, "value": $0.value.map { "\($0)" } ?? "", "id": $0.identifier, "at": four($0.frame)] }
    }
}

/// Before and after each touch XCTest waits until every app in front has nothing left to do: two
/// seconds of a chat that stands still long before. XCTest has a switch for that, one of its own
/// that it tells nobody of. Where it is gone one day, reading is only slower.
enum Rest {
    static func skipped() -> Bool {
        guard let kind = NSClassFromString("XCUIApplicationProcess") else { return false }
        let yes: @convention(block) (AnyObject) -> Bool = { _ in true }
        return ["shouldSkipPreEventQuiescence", "shouldSkipPostEventQuiescence"].allSatisfy { name in
            guard let asked = class_getInstanceMethod(kind, NSSelectorFromString(name)),
                  let type = method_getTypeEncoding(asked), ["B", "c"].contains(String(cString: type).first.map(String.init) ?? "")
            else { return false }
            method_setImplementation(asked, imp_implementationWithBlock(yes))
            return true
        }
    }
}

/// One caller, who writes lines and gets a line of JSON for each.
final class Wire {
    private var end: Int32 = -1
    private var read = Data()

    /// Waits for the caller, two minutes at most.
    init?(port: UInt16) {
        let door = socket(AF_INET, SOCK_STREAM, 0)
        guard door >= 0 else { return nil }
        defer { close(door) }
        var on: Int32 = 1
        setsockopt(door, SOL_SOCKET, SO_REUSEADDR, &on, socklen_t(MemoryLayout<Int32>.size))
        var at = sockaddr_in()
        at.sin_len = UInt8(MemoryLayout<sockaddr_in>.size)
        at.sin_family = sa_family_t(AF_INET)
        at.sin_port = port.bigEndian
        at.sin_addr.s_addr = inet_addr("127.0.0.1")
        let bound = withUnsafePointer(to: &at) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { bind(door, $0, socklen_t(MemoryLayout<sockaddr_in>.size)) }
        }
        guard bound == 0, listen(door, 1) == 0 else { return nil }
        var waits = pollfd(fd: door, events: Int16(POLLIN), revents: 0)
        guard poll(&waits, 1, 120_000) == 1 else { return nil }
        end = accept(door, nil, nil)
        guard end >= 0 else { return nil }
        setsockopt(end, SOL_SOCKET, SO_NOSIGPIPE, &on, socklen_t(MemoryLayout<Int32>.size))
        // A Mac that says nothing for an hour is gone (the user may have paused it for a while).
        var long = timeval(tv_sec: 3600, tv_usec: 0)
        setsockopt(end, SOL_SOCKET, SO_RCVTIMEO, &long, socklen_t(MemoryLayout<timeval>.size))
    }

    deinit { if end >= 0 { close(end) } }

    /// The next line, without its end; nothing once the caller is gone.
    func line() -> String? {
        while true {
            if let stop = read.firstIndex(of: 10) {
                let line = String(decoding: read[read.startIndex..<stop], as: UTF8.self)
                read.removeSubrange(read.startIndex...stop)
                return line
            }
            guard read.count < 4096 else { return nil }
            var some = [UInt8](repeating: 0, count: 1024)
            let got = recv(end, &some, some.count, 0)
            guard got > 0 else { return nil }
            read.append(contentsOf: some[0..<got])
        }
    }

    func answer(_ told: [String: Any]) {
        guard var bytes = try? JSONSerialization.data(withJSONObject: told) else { return }
        bytes.append(10)
        bytes.withUnsafeBytes { all in
            var sent = 0
            while sent < all.count {
                let more = send(end, all.baseAddress! + sent, all.count - sent, 0)
                if more <= 0 { return }
                sent += more
            }
        }
    }
}
