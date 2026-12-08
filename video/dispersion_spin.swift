// Renders a short spinning illustration of dispersion: a white beam enters the
// dense flint prism from `prism()` (n = 1.728 at the sodium D line, B–G
// dispersion 0.046) at minimum deviation and splits into 16 wavelength bands
// from 400 to 700 nm. Each band's index comes from Cauchy's equation, fitted as
// in Dielectric::ior_at(), and its path from Snell's law at both faces.
// Same look as photongrid_spin.swift; writes an H.264 mp4 with AVFoundation.
//
//   swift video/dispersion_spin.swift video/dispersion_spin.mp4

import AVFoundation
import CoreGraphics
import Foundation

let W = 1920, H = 1080, FPS: Int32 = 30, SECONDS = 7.0
let frames = Int(SECONDS * Double(FPS))
let out = URL(fileURLWithPath: CommandLine.arguments.count > 1
    ? CommandLine.arguments[1] : "dispersion_spin.mp4")
try? FileManager.default.removeItem(at: out)

// Dispersion is multiplied by this so the fan reads at video size. 1 = true flint.
let EXAGGERATE = 2.5

typealias RGB = (r: Double, g: Double, b: Double)
let BG: RGB = (0.035, 0.065, 0.12)
let LINE: RGB = (0.70, 0.80, 0.92)
let GOLD: RGB = (0.941, 0.659, 0.0)

// --- physics, in the prism's 2D cross-section (u right, v up the triangle) ---
struct P { var u, v: Double }
func + (a: P, b: P) -> P { P(u: a.u + b.u, v: a.v + b.v) }
func - (a: P, b: P) -> P { P(u: a.u - b.u, v: a.v - b.v) }
func * (a: P, s: Double) -> P { P(u: a.u * s, v: a.v * s) }
func dot(_ a: P, _ b: P) -> Double { a.u * b.u + a.v * b.v }
func len(_ a: P) -> Double { dot(a, a).squareRoot() }

/// Snell's law; nrm faces against d, eta = n1 / n2.
func refract(_ d: P, _ nrm: P, _ eta: Double) -> P {
    let cosi = -dot(nrm, d)
    let k = 1 - eta * eta * (1 - cosi * cosi)
    return d * eta + nrm * (eta * cosi - k.squareRoot())
}

/// Where the ray o + t d crosses the line through a and b.
func hit(_ o: P, _ d: P, _ a: P, _ b: P) -> P {
    let e = b - a
    let den = d.u * (-e.v) - d.v * (-e.u)
    let t = ((a.u - o.u) * (-e.v) - (a.v - o.v) * (-e.u)) / den
    return o + d * t
}

let nD = 1.728, dispersion = 0.046 * EXAGGERATE
func rsq(_ l: Double) -> Double { 1 / (l * l) }
let cauchyB = dispersion / (rsq(430.8) - rsq(686.7))
let cauchyA = nD - cauchyB * rsq(589.3)
func ior(_ nm: Double) -> Double { cauchyA + cauchyB * rsq(nm) }

// 60° prism, side 2
let A = P(u: -1, v: 0), B = P(u: 1, v: 0), C = P(u: 0, v: 3.0.squareRoot())
let leftN = P(u: -3.0.squareRoot() / 2, v: 0.5)   // outward
let rightN = P(u: 3.0.squareRoot() / 2, v: 0.5)   // outward
let entry = A + (C - A) * 0.5

// Incoming direction: the sodium D ray runs parallel to the base inside (minimum deviation).
let dIn = refract(P(u: -1, v: 0), leftN * -1, nD) * -1

func colour(_ w: Double) -> RGB {  // color::from_wavelength
    var c: RGB
    switch w {
    case ..<440: c = ((440 - w) / 60, 0, 1)
    case ..<490: c = (0, (w - 440) / 50, 1)
    case ..<510: c = (0, 1, (510 - w) / 20)
    case ..<580: c = ((w - 510) / 70, 1, 0)
    case ..<645: c = (1, (645 - w) / 65, 0)
    default: c = (1, 0, 0)
    }
    let f = w < 420 ? 0.3 + 0.7 * (w - 380) / 40 : w > 700 ? 0.3 + 0.7 * (780 - w) / 80 : 1
    return (c.r * f, c.g * f, c.b * f)
}

// Screen: perpendicular to the sodium D exit ray, 4.2 past the prism
let exitD = refract(P(u: 1, v: 0), rightN * -1, nD)
let screenC = P(u: 0.5, v: entry.v) + exitD * 4.2
let screenT = P(u: -exitD.v, v: exitD.u)

struct Band { var path: [P]; var c: RGB; var length: Double }
let bandCount = 16
var bands: [Band] = (0..<bandCount).map { i in
    let nm = 400 + (Double(i) + 0.5) * 300 / Double(bandCount)
    let n = ior(nm)
    let inside = refract(dIn, leftN, 1 / n)
    let x = hit(entry, inside, B, C)
    let outD = refract(inside, rightN * -1, n)
    let s = hit(x, outD, screenC, screenC + screenT)
    let start = entry - dIn * 3.4
    let path = [start, entry, x, s]
    var l = 0.0
    for k in 0..<3 { l += len(path[k + 1] - path[k]) }
    return Band(path: path, c: colour(nm), length: l)
}
// Normalise so the 16 bands add up to white, like the photon tint in the code.
let sum = bands.reduce((0.0, 0.0, 0.0)) { ($0.0 + $1.c.r, $0.1 + $1.c.g, $0.2 + $1.c.b) }
for i in bands.indices {
    bands[i].c = (bands[i].c.r / sum.0, bands[i].c.g / sum.1, bands[i].c.b / sum.2)
}

// --- 3D: cross-section in the x–z plane, prism extruded along y ---
struct V { var x, y, z: Double }
func + (a: V, b: V) -> V { V(x: a.x + b.x, y: a.y + b.y, z: a.z + b.z) }
func - (a: V, b: V) -> V { V(x: a.x - b.x, y: a.y - b.y, z: a.z - b.z) }
func * (a: V, s: Double) -> V { V(x: a.x * s, y: a.y * s, z: a.z * s) }
let beamY = 0.7, prismH = 1.4
func to3(_ p: P, _ y: Double = beamY) -> V { V(x: p.u, y: y, z: -p.v) }

// centre the camera on the whole setup, light source to screen, so it stays framed while it spins
let midP = (bands[0].path[0] + screenC) * 0.5
let target = V(x: midP.u, y: 0.55, z: -midP.v)
let tilt = 30.0 * .pi / 180
let camDist = 10.5
let focal = 1080.0 * 1.35

func project(_ p0: V, _ yaw: Double) -> (x: Double, y: Double, depth: Double) {
    let p = p0 - target
    let cy = cos(yaw), sy = sin(yaw)
    let x1 = cy * p.x + sy * p.z, z1 = -sy * p.x + cy * p.z
    let ct = cos(tilt), st = sin(tilt)
    let y2 = ct * p.y - st * z1, z2 = st * p.y + ct * z1
    let zc = camDist - z2
    let s = focal / zc
    return (Double(W) / 2 + x1 * s, Double(H) / 2 - y2 * s, zc)
}

func depthAlpha(_ zc: Double) -> Double {
    let t = (zc - (camDist - 4)) / 8
    return max(0.3, min(1.0, 1.0 - 0.6 * t))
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

/// A single band on its own is 1/16 of white: brighten it once the bands separate.
func boost(_ c: RGB, _ k: Double) -> RGB { (min(1, c.r * k), min(1, c.g * k), min(1, c.b * k)) }

/// Point at arc length s along a band's path.
func along(_ b: Band, _ s0: Double) -> V {
    var s = s0
    for k in 0..<3 {
        let l = len(b.path[k + 1] - b.path[k])
        if s <= l { return to3(b.path[k] + (b.path[k + 1] - b.path[k]) * (s / l)) }
        s -= l
    }
    return to3(b.path[3])
}

func draw(_ ctx: CGContext, frame: Int) {
    let t = Double(frame) / Double(frames)
    let yaw = 0.45 + t * 2 * .pi  // one full turn; loops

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

    // floor grid around the setup
    for i in 0...20 {
        let c = Double(i) * 0.5
        line(ctx, V(x: -4 + c, y: 0, z: 2), V(x: -4 + c, y: 0, z: -6), yaw, LINE, 0.12, 1.3, pieces: 8)
        line(ctx, V(x: -4, y: 0, z: 2 - c * 0.8), V(x: 6, y: 0, z: 2 - c * 0.8), yaw, LINE, 0.12, 1.3, pieces: 8)
    }

    // screen card
    let offs = bands.map { dot($0.path[3] - screenC, screenT) }
    let s0 = screenC + screenT * (offs.min()! - 0.35), s1 = screenC + screenT * (offs.max()! + 0.35)
    let corners = [to3(s0, 0), to3(s1, 0), to3(s1, 1.4), to3(s0, 1.4)]
    ctx.setFillColor(red: LINE.r, green: LINE.g, blue: LINE.b, alpha: 0.05)
    let cp = corners.map { project($0, yaw) }
    ctx.move(to: CGPoint(x: cp[0].x, y: cp[0].y))
    for q in cp.dropFirst() { ctx.addLine(to: CGPoint(x: q.x, y: q.y)) }
    ctx.closePath(); ctx.fillPath()
    for k in 0..<4 { line(ctx, corners[k], corners[(k + 1) % 4], yaw, LINE, 0.5, 1.6) }

    // prism: soft glass faces + wireframe
    let tri = [A, B, C]
    ctx.setFillColor(red: 0.55, green: 0.75, blue: 1.0, alpha: 0.06)
    for k in 0..<3 {
        let a = tri[k], b = tri[(k + 1) % 3]
        let q = [to3(a, 0), to3(b, 0), to3(b, prismH), to3(a, prismH)].map { project($0, yaw) }
        ctx.move(to: CGPoint(x: q[0].x, y: q[0].y))
        for p in q.dropFirst() { ctx.addLine(to: CGPoint(x: p.x, y: p.y)) }
        ctx.closePath(); ctx.fillPath()
    }
    for k in 0..<3 {
        let a = tri[k], b = tri[(k + 1) % 3]
        line(ctx, to3(a, 0), to3(b, 0), yaw, LINE, 0.85, 2.2)
        line(ctx, to3(a, prismH), to3(b, prismH), yaw, LINE, 0.85, 2.2)
        line(ctx, to3(a, 0), to3(a, prismH), yaw, LINE, 0.85, 2.2)
    }

    // light adds up: overlapping bands make white
    ctx.setBlendMode(.plusLighter)

    // steady beams
    for b in bands {
        for k in 0..<3 {
            line(ctx, to3(b.path[k]), to3(b.path[k + 1]), yaw, k == 0 ? b.c : boost(b.c, 6), k == 0 ? 0.9 : 0.75, k == 0 ? 7 : 3.2, pieces: 6)
        }
    }

    // pulses travelling along the beams, 5 per band, 3 laps per clip
    let pulses = 5
    for b in bands {
        for k in 0..<pulses {
            let f = (Double(k) / Double(pulses) + t * 3).truncatingRemainder(dividingBy: 1)
            let head = f * b.length
            let tail = max(0, head - 0.7)
            let steps = 6
            for j in 0..<steps {
                let sa = tail + (head - tail) * Double(j) / Double(steps)
                let sb = tail + (head - tail) * Double(j + 1) / Double(steps)
                let a = project(along(b, sa), yaw), c = project(along(b, sb), yaw)
                let al = 2.2 * Double(j + 1) / Double(steps) * depthAlpha(c.depth)
                let bc = boost(b.c, 6)
                ctx.setStrokeColor(red: bc.r, green: bc.g, blue: bc.b, alpha: min(1, al))
                ctx.setLineWidth(6)
                ctx.move(to: CGPoint(x: a.x, y: a.y))
                ctx.addLine(to: CGPoint(x: c.x, y: c.y))
                ctx.strokePath()
            }
        }
    }

    // the spectrum on the screen
    for b in bands {
        let p = b.path[3]
        let q0 = project(to3(p, beamY - 0.35), yaw), q1 = project(to3(p, beamY + 0.35), yaw)
        let sc = boost(b.c, 9)
        ctx.setStrokeColor(red: sc.r, green: sc.g, blue: sc.b, alpha: 0.9)
        ctx.setLineWidth(5)
        ctx.move(to: CGPoint(x: q0.x, y: q0.y))
        ctx.addLine(to: CGPoint(x: q1.x, y: q1.y))
        ctx.strokePath()
    }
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
