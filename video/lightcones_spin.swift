// Renders a short spinning illustration of the light cones in build_caustics():
// one point light, three stones, and for each stone a cone from the light that
// just touches the stone's bounding sphere, cos θmax = √(1 − (r/d)²). Photons
// stream out of the light inside the cones only. Same look as
// photongrid_spin.swift; writes an H.264 mp4 with AVFoundation.
//
//   swift video/lightcones_spin.swift video/lightcones_spin.mp4

import AVFoundation
import CoreGraphics
import Foundation

let W = 1920, H = 1080, FPS: Int32 = 30, SECONDS = 7.0
let frames = Int(SECONDS * Double(FPS))
let out = URL(fileURLWithPath: CommandLine.arguments.count > 1
    ? CommandLine.arguments[1] : "lightcones_spin.mp4")
try? FileManager.default.removeItem(at: out)

typealias RGB = (r: Double, g: Double, b: Double)
// Poster palette
let BG: RGB = (0.035, 0.065, 0.12)
let LINE: RGB = (0.70, 0.80, 0.92)
let GOLD: RGB = (0.941, 0.659, 0.0)
let PHOTON: RGB = (1.0, 0.80, 0.35)

struct V { var x, y, z: Double }
func + (a: V, b: V) -> V { V(x: a.x + b.x, y: a.y + b.y, z: a.z + b.z) }
func - (a: V, b: V) -> V { V(x: a.x - b.x, y: a.y - b.y, z: a.z - b.z) }
func * (a: V, s: Double) -> V { V(x: a.x * s, y: a.y * s, z: a.z * s) }
func dot(_ a: V, _ b: V) -> Double { a.x * b.x + a.y * b.y + a.z * b.z }
func cross(_ a: V, _ b: V) -> V { V(x: a.y * b.z - a.z * b.y, y: a.z * b.x - a.x * b.z, z: a.x * b.y - a.y * b.x) }
func len(_ a: V) -> Double { dot(a, a).squareRoot() }
func norm(_ a: V) -> V { a * (1 / len(a)) }

// Seeded SplitMix64, like src/utils.rs
var seed: UInt64 = 0x11C0_4E5
func rnd() -> Double {
    seed &+= 0x9E37_79B9_7F4A_7C15
    var z = seed
    z = (z ^ (z >> 30)) &* 0xBF58_476D_1CE4_E5B9
    z = (z ^ (z >> 27)) &* 0x94D0_49BB_1331_11EB
    z ^= z >> 31
    return Double(z >> 11) / Double(1 << 53)
}

// Scene
let light = V(x: 0, y: 3.3, z: 0)
struct Stone { var center: V; var r: Double; var tint: RGB }
let stones: [Stone] = [
    Stone(center: V(x: 0.0, y: 0.55, z: 1.9), r: 0.62, tint: (0.45, 0.62, 1.0)),    // sapphire
    Stone(center: V(x: -1.75, y: 0.45, z: -0.9), r: 0.50, tint: (1.0, 0.42, 0.48)), // ruby
    Stone(center: V(x: 1.6, y: 0.48, z: -1.1), r: 0.55, tint: (0.92, 0.95, 1.0)),   // diamond
]

// Round brilliant, simplified: table ring, girdle ring, culet. Bounding sphere = r.
func gemEdges(_ s: Stone) -> [(V, V)] {
    let n = 8, g = s.r * 0.95
    let girdleY = s.center.y + 0.08 * s.r, tableY = s.center.y + 0.42 * s.r
    let culet = V(x: s.center.x, y: s.center.y - 0.88 * s.r, z: s.center.z)
    var girdle: [V] = [], table: [V] = []
    for i in 0..<n {
        let a = Double(i) / Double(n) * 2 * .pi
        girdle.append(V(x: s.center.x + g * cos(a), y: girdleY, z: s.center.z + g * sin(a)))
        let b = a + .pi / Double(n)
        table.append(V(x: s.center.x + 0.55 * g * cos(b), y: tableY, z: s.center.z + 0.55 * g * sin(b)))
    }
    var e: [(V, V)] = []
    for i in 0..<n {
        let j = (i + 1) % n
        e.append((girdle[i], girdle[j]))
        e.append((table[i], table[j]))
        e.append((table[i], girdle[i]))
        e.append((table[i], girdle[j]))
        e.append((girdle[i], culet))
    }
    return e
}

// Cone tangent to each bounding sphere
struct Cone { var axis: V; var cosMax: Double; var u: V; var v: V; var reach: Double }
let cones: [Cone] = stones.map { s in
    let d = len(s.center - light)
    let axis = norm(s.center - light)
    let up = abs(axis.y) > 0.9 ? V(x: 1, y: 0, z: 0) : V(x: 0, y: 1, z: 0)
    let u = norm(cross(axis, up)), v = cross(axis, u)
    return Cone(axis: axis, cosMax: (1 - (s.r / d) * (s.r / d)).squareRoot(), u: u, v: v,
                reach: (d * d - s.r * s.r).squareRoot())
}

func coneDir(_ c: Cone, cosT: Double, phi: Double) -> V {
    let sinT = (1 - cosT * cosT).squareRoot()
    return c.axis * cosT + c.u * (sinT * cos(phi)) + c.v * (sinT * sin(phi))
}

// Distance from the light along dir to the first hit on sphere s
func hitDistance(_ dir: V, _ s: Stone) -> Double {
    let oc = light - s.center
    let b = dot(oc, dir), c = dot(oc, oc) - s.r * s.r
    let disc = max(0, b * b - c)
    return -b - disc.squareRoot()
}

// Photons: sampled exactly like build_caustics(): cos θ = 1 − ξ1(1 − cos θmax), φ = 2πξ2.
// Each loops a whole number of times over the clip, so the video loops.
struct Photon { var dir: V; var stop: Double; var phase: Double; var cycles: Double }
var photons: [Photon] = []
for (k, c) in cones.enumerated() {
    for _ in 0..<70 {
        let cosT = 1 - rnd() * (1 - c.cosMax)
        let dir = coneDir(c, cosT: cosT, phi: rnd() * 2 * .pi)
        photons.append(Photon(dir: dir, stop: hitDistance(dir, stones[k]), phase: rnd(),
                              cycles: Double(4 + Int(rnd() * 3))))
    }
}

// Camera
let target = V(x: 0, y: 1.25, z: 0)
let tilt = 20.0 * .pi / 180
let camDist = 9.5
let focal = 1080.0 * 1.45

func project(_ p0: V, _ yaw: Double) -> (x: Double, y: Double, depth: Double, scale: Double) {
    let p = p0 - target
    let cy = cos(yaw), sy = sin(yaw)
    let x1 = cy * p.x + sy * p.z, z1 = -sy * p.x + cy * p.z
    let ct = cos(tilt), st = sin(tilt)
    let y2 = ct * p.y - st * z1, z2 = st * p.y + ct * z1
    let zc = camDist - z2
    let s = focal / zc
    return (Double(W) / 2 + x1 * s, Double(H) / 2 - y2 * s, zc, s)
}

func depthAlpha(_ zc: Double) -> Double {
    let t = (zc - (camDist - 3)) / 6
    return max(0.25, min(1.0, 1.0 - 0.7 * t))
}

func line(_ ctx: CGContext, _ a: V, _ b: V, _ yaw: Double, _ c: RGB, _ alpha: Double, _ width: CGFloat, pieces: Int = 1) {
    for s in 0..<pieces {
        let p0 = a + (b - a) * (Double(s) / Double(pieces))
        let p1 = a + (b - a) * (Double(s + 1) / Double(pieces))
        let q0 = project(p0, yaw), q1 = project(p1, yaw)
        ctx.setStrokeColor(red: c.r, green: c.g, blue: c.b, alpha: alpha * depthAlpha((q0.depth + q1.depth) / 2))
        ctx.setLineWidth(width)
        ctx.move(to: CGPoint(x: q0.x, y: q0.y))
        ctx.addLine(to: CGPoint(x: q1.x, y: q1.y))
        ctx.strokePath()
    }
}

func draw(_ ctx: CGContext, frame: Int) {
    let t = Double(frame) / Double(frames)
    let yaw = 0.3 + t * 2 * .pi  // one full turn; loops

    ctx.setFillColor(red: BG.r, green: BG.g, blue: BG.b, alpha: 1)
    ctx.fill(CGRect(x: 0, y: 0, width: W, height: H))
    ctx.saveGState()
    ctx.translateBy(x: 0, y: CGFloat(H))
    ctx.scaleBy(x: 1, y: -1)
    ctx.setLineCap(.round)

    let space = CGColorSpaceCreateDeviceRGB()
    let glow = CGGradient(colorsSpace: space,
                          colors: [CGColor(red: 0.10, green: 0.17, blue: 0.30, alpha: 1),
                                   CGColor(red: BG.r, green: BG.g, blue: BG.b, alpha: 1)] as CFArray,
                          locations: [0, 1])!
    ctx.drawRadialGradient(glow, startCenter: CGPoint(x: W / 2, y: H / 2), startRadius: 0,
                           endCenter: CGPoint(x: W / 2, y: H / 2),
                           endRadius: CGFloat(hypot(Double(W), Double(H)) / 2 + 20), options: [.drawsAfterEndLocation])

    // floor grid
    let ext = 4.0
    for i in 0...16 {
        let c = -ext + Double(i) * 0.5
        line(ctx, V(x: c, y: 0, z: -ext), V(x: c, y: 0, z: ext), yaw, LINE, 0.16, 1.4, pieces: 8)
        line(ctx, V(x: -ext, y: 0, z: c), V(x: ext, y: 0, z: c), yaw, LINE, 0.16, 1.4, pieces: 8)
    }

    // stones and their bounding spheres
    for s in stones {
        for (a, b) in gemEdges(s) { line(ctx, a, b, yaw, s.tint, 0.9, 2.0) }
        let q = project(s.center, yaw), rp = s.r * q.scale
        ctx.setStrokeColor(red: LINE.r, green: LINE.g, blue: LINE.b, alpha: 0.45)
        ctx.setLineWidth(1.6)
        ctx.setLineDash(phase: 0, lengths: [8, 7])
        ctx.strokeEllipse(in: CGRect(x: q.x - rp, y: q.y - rp, width: 2 * rp, height: 2 * rp))
        ctx.setLineDash(phase: 0, lengths: [])
    }

    // cones: soft fill + generators + the rim where the cone touches the sphere
    let lp = project(light, yaw)
    for c in cones {
        var rim: [V] = []
        let n = 64
        for i in 0...n {
            let phi = Double(i) / Double(n) * 2 * .pi
            rim.append(light + coneDir(c, cosT: c.cosMax, phi: phi) * c.reach)
        }
        // fill: fan of triangles from the apex
        ctx.setFillColor(red: GOLD.r, green: GOLD.g, blue: GOLD.b, alpha: 0.045)
        for i in 0..<n {
            let a = project(rim[i], yaw), b = project(rim[i + 1], yaw)
            ctx.move(to: CGPoint(x: lp.x, y: lp.y))
            ctx.addLine(to: CGPoint(x: a.x, y: a.y))
            ctx.addLine(to: CGPoint(x: b.x, y: b.y))
            ctx.closePath()
            ctx.fillPath()
        }
        for i in stride(from: 0, to: n, by: 8) { line(ctx, light, rim[i], yaw, GOLD, 0.35, 1.4, pieces: 6) }
        for i in 0..<n { line(ctx, rim[i], rim[i + 1], yaw, GOLD, 0.95, 2.6) }
        line(ctx, light, light + c.axis * c.reach, yaw, GOLD, 0.25, 1.2, pieces: 6)
    }

    // photons: short streaks travelling from the light to the sphere
    for p in photons {
        let f = (t * p.cycles + p.phase).truncatingRemainder(dividingBy: 1)
        let head = f * p.stop * 1.08
        if head > p.stop { continue }  // brief gap before re-emission
        let tail = max(0, head - 0.45)
        let fade = min(1, head / 0.4)
        let a = project(light + p.dir * tail, yaw), b = project(light + p.dir * head, yaw)
        let al = fade * depthAlpha(b.depth)
        ctx.setStrokeColor(red: PHOTON.r, green: PHOTON.g, blue: PHOTON.b, alpha: 0.55 * al)
        ctx.setLineWidth(2.4)
        ctx.move(to: CGPoint(x: a.x, y: a.y))
        ctx.addLine(to: CGPoint(x: b.x, y: b.y))
        ctx.strokePath()
        ctx.setFillColor(red: 1, green: 0.88, blue: 0.55, alpha: al)
        ctx.fillEllipse(in: CGRect(x: b.x - 3.2, y: b.y - 3.2, width: 6.4, height: 6.4))
    }

    // the light
    let lg = CGGradient(colorsSpace: space,
                        colors: [CGColor(red: 1, green: 0.95, blue: 0.8, alpha: 0.9),
                                 CGColor(red: GOLD.r, green: GOLD.g, blue: GOLD.b, alpha: 0)] as CFArray,
                        locations: [0, 1])!
    ctx.drawRadialGradient(lg, startCenter: CGPoint(x: lp.x, y: lp.y), startRadius: 0,
                           endCenter: CGPoint(x: lp.x, y: lp.y), endRadius: 60, options: [])
    ctx.setFillColor(red: 1, green: 1, blue: 1, alpha: 1)
    ctx.fillEllipse(in: CGRect(x: lp.x - 9, y: lp.y - 9, width: 18, height: 18))
    ctx.restoreGState()
}

// Writer
let writer = try AVAssetWriter(outputURL: out, fileType: .mp4)
let input = AVAssetWriterInput(mediaType: .video, outputSettings: [
    AVVideoCodecKey: AVVideoCodecType.h264,
    AVVideoWidthKey: W, AVVideoHeightKey: H,
    AVVideoCompressionPropertiesKey: [
        AVVideoAverageBitRateKey: 16_000_000,
        AVVideoProfileLevelKey: AVVideoProfileLevelH264HighAutoLevel,
        AVVideoMaxKeyFrameIntervalKey: 30,
    ],
])
input.expectsMediaDataInRealTime = false
let adaptor = AVAssetWriterInputPixelBufferAdaptor(assetWriterInput: input, sourcePixelBufferAttributes: [
    kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_32BGRA,
    kCVPixelBufferWidthKey as String: W, kCVPixelBufferHeightKey as String: H,
])
writer.add(input)
writer.startWriting()
writer.startSession(atSourceTime: .zero)

for f in 0..<frames {
    while !input.isReadyForMoreMediaData { usleep(1000) }
    var pb: CVPixelBuffer?
    CVPixelBufferPoolCreatePixelBuffer(nil, adaptor.pixelBufferPool!, &pb)
    let buf = pb!
    CVPixelBufferLockBaseAddress(buf, [])
    let ctx = CGContext(data: CVPixelBufferGetBaseAddress(buf), width: W, height: H, bitsPerComponent: 8,
                        bytesPerRow: CVPixelBufferGetBytesPerRow(buf), space: CGColorSpaceCreateDeviceRGB(),
                        bitmapInfo: CGImageAlphaInfo.premultipliedFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue)!
    ctx.setShouldAntialias(true)
    draw(ctx, frame: f)
    CVPixelBufferUnlockBaseAddress(buf, [])
    adaptor.append(buf, withPresentationTime: CMTime(value: CMTimeValue(f), timescale: FPS))
}
input.markAsFinished()
let done = DispatchSemaphore(value: 0)
writer.finishWriting { done.signal() }
done.wait()
if writer.status != .completed { print("failed:", writer.error as Any); exit(1) }
print("wrote \(out.path): \(frames) frames, \(W)x\(H) @ \(FPS) fps")
