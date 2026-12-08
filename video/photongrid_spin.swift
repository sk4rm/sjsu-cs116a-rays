// Renders a short spinning illustration of PhotonGrid: the 3×3×3 block of
// cells around a shaded point, the gather sphere (radius = cell size) and the
// photons inside it. Writes an H.264 mp4 with AVFoundation, no extra installs.
//
//   swift video/photongrid_spin.swift video/photongrid_spin.mp4

import AVFoundation
import CoreGraphics
import Foundation

let W = 1920, H = 1080, FPS: Int32 = 30, SECONDS = 6.0
let frames = Int(SECONDS * Double(FPS))
let out = URL(fileURLWithPath: CommandLine.arguments.count > 1
    ? CommandLine.arguments[1] : "photongrid_spin.mp4")
try? FileManager.default.removeItem(at: out)

// Poster palette
let BG = (r: 0.035, g: 0.065, b: 0.12)
let LINE = (r: 0.70, g: 0.80, b: 0.92)
let GOLD = (r: 0.941, g: 0.659, b: 0.0)

struct V { var x, y, z: Double }
func + (a: V, b: V) -> V { V(x: a.x + b.x, y: a.y + b.y, z: a.z + b.z) }
func * (a: V, s: Double) -> V { V(x: a.x * s, y: a.y * s, z: a.z * s) }
func dist(_ a: V, _ b: V) -> Double {
    let d = V(x: a.x - b.x, y: a.y - b.y, z: a.z - b.z)
    return (d.x * d.x + d.y * d.y + d.z * d.z).squareRoot()
}

// Seeded SplitMix64, like src/utils.rs
var seed: UInt64 = 0x5EED_1234
func rnd() -> Double {
    seed &+= 0x9E37_79B9_7F4A_7C15
    var z = seed
    z = (z ^ (z >> 30)) &* 0xBF58_476D_1CE4_E5B9
    z = (z ^ (z >> 27)) &* 0x94D0_49BB_1331_11EB
    z ^= z >> 31
    return Double(z >> 11) / Double(1 << 53)
}

// Scene: cells span [-1.5, 1.5]^3, cell size 1, gather radius 1.
let query = V(x: 0.22, y: -0.12, z: 0.15)
let radius = 1.0
var photons: [V] = (0..<520).map { _ in V(x: rnd() * 3 - 1.5, y: rnd() * 3 - 1.5, z: rnd() * 3 - 1.5) }
// a few extra near the query point so the gather looks populated
photons += (0..<60).map { _ in
    var p: V
    repeat { p = V(x: rnd() * 2 - 1, y: rnd() * 2 - 1, z: rnd() * 2 - 1) } while dist(p, V(x: 0, y: 0, z: 0)) > 1
    return query + p * 0.95
}

// Camera
let tilt = 24.0 * .pi / 180
let camDist = 7.2
let focal = 1080.0 * 1.25

func project(_ p: V, _ yaw: Double) -> (x: Double, y: Double, depth: Double, scale: Double) {
    let cy = cos(yaw), sy = sin(yaw)
    let x1 = cy * p.x + sy * p.z, z1 = -sy * p.x + cy * p.z
    let ct = cos(tilt), st = sin(tilt)
    let y2 = ct * p.y - st * z1, z2 = st * p.y + ct * z1
    let zc = camDist - z2  // distance in front of camera
    let s = focal / zc
    return (Double(W) / 2 + x1 * s, Double(H) / 2 - y2 * s, zc, s)
}

// Lattice segments (one per cell edge), flagged if on the centre cell
var segments: [(V, V, Bool)] = []
let g = [-1.5, -0.5, 0.5, 1.5]
for i in 0..<4 { for j in 0..<4 { for k in 0..<3 {
    let inner = (1...2).contains(i) && (1...2).contains(j) && k == 1
    segments.append((V(x: g[k], y: g[i], z: g[j]), V(x: g[k + 1], y: g[i], z: g[j]), inner))
    segments.append((V(x: g[i], y: g[k], z: g[j]), V(x: g[i], y: g[k + 1], z: g[j]), inner))
    segments.append((V(x: g[i], y: g[j], z: g[k]), V(x: g[i], y: g[j], z: g[k + 1]), inner))
}}}

func depthAlpha(_ zc: Double) -> Double {
    // near ≈ camDist-2.6, far ≈ camDist+2.6
    let t = (zc - (camDist - 2.6)) / 5.2
    return max(0.18, min(1.0, 1.0 - 0.8 * t))
}

func ease(_ t: Double) -> Double { t < 0 ? 0 : t > 1 ? 1 : t * t * (3 - 2 * t) }

func draw(_ ctx: CGContext, frame: Int) {
    let t = Double(frame) / Double(frames)
    let yaw = 0.35 + t * .pi / 2  // a quarter turn: the grid has 90° symmetry, so the clip loops
    let fadeIn = 1.0  // no baked-in fade, so the clip loops; fade in Resolve if wanted

    ctx.setFillColor(red: BG.r, green: BG.g, blue: BG.b, alpha: 1)
    ctx.fill(CGRect(x: 0, y: 0, width: W, height: H))
    // flip to y-down
    ctx.saveGState()
    ctx.translateBy(x: 0, y: CGFloat(H))
    ctx.scaleBy(x: 1, y: -1)
    ctx.setLineCap(.round)

    // soft vignette glow behind the grid
    let glow = CGGradient(colorsSpace: CGColorSpaceCreateDeviceRGB(),
                          colors: [CGColor(red: 0.10, green: 0.17, blue: 0.30, alpha: 1),
                                   CGColor(red: BG.r, green: BG.g, blue: BG.b, alpha: 1)] as CFArray,
                          locations: [0, 1])!
    ctx.drawRadialGradient(glow, startCenter: CGPoint(x: W / 2, y: H / 2), startRadius: 0,
                           endCenter: CGPoint(x: W / 2, y: H / 2), endRadius: CGFloat(hypot(Double(W), Double(H)) / 2 + 20), options: [.drawsAfterEndLocation])

    // lattice, split into short pieces for depth cueing
    for (a, b, inner) in segments where !inner {
        let n = 8
        for s in 0..<n {
            let p0 = a + (b + a * -1) * (Double(s) / Double(n))
            let p1 = a + (b + a * -1) * (Double(s + 1) / Double(n))
            let q0 = project(p0, yaw), q1 = project(p1, yaw)
            let al = depthAlpha((q0.depth + q1.depth) / 2) * 0.75 * fadeIn
            ctx.setStrokeColor(red: LINE.r, green: LINE.g, blue: LINE.b, alpha: al)
            ctx.setLineWidth(2.2)
            ctx.move(to: CGPoint(x: q0.x, y: q0.y))
            ctx.addLine(to: CGPoint(x: q1.x, y: q1.y))
            ctx.strokePath()
        }
    }

    // photons: sort back to front
    let projected = photons.map { p -> (V, (x: Double, y: Double, depth: Double, scale: Double)) in (p, project(p, yaw)) }
        .sorted { $0.1.depth > $1.1.depth }

    // gather sphere
    let qc = project(query, yaw)
    let rpx = radius * qc.scale
    ctx.setFillColor(red: GOLD.r, green: GOLD.g, blue: GOLD.b, alpha: 0.10 * fadeIn)
    ctx.fillEllipse(in: CGRect(x: qc.x - rpx, y: qc.y - rpx, width: 2 * rpx, height: 2 * rpx))
    ctx.setStrokeColor(red: GOLD.r, green: GOLD.g, blue: GOLD.b, alpha: 0.55 * fadeIn)
    ctx.setLineWidth(2.0)
    ctx.setLineDash(phase: 0, lengths: [10, 8])
    ctx.strokeEllipse(in: CGRect(x: qc.x - rpx, y: qc.y - rpx, width: 2 * rpx, height: 2 * rpx))
    ctx.setLineDash(phase: 0, lengths: [])

    for (p, q) in projected {
        let inside = dist(p, query) <= radius
        let al = depthAlpha(q.depth) * fadeIn
        let r = (inside ? 5.0 : 3.0) * q.scale / (focal / camDist)
        if inside {
            ctx.setFillColor(red: GOLD.r, green: GOLD.g, blue: GOLD.b, alpha: 0.25 * al)
            ctx.fillEllipse(in: CGRect(x: q.x - 2.2 * r, y: q.y - 2.2 * r, width: 4.4 * r, height: 4.4 * r))
            ctx.setFillColor(red: 1.0, green: 0.80, blue: 0.35, alpha: al)
        } else {
            ctx.setFillColor(red: LINE.r, green: LINE.g, blue: LINE.b, alpha: 0.45 * al)
        }
        ctx.fillEllipse(in: CGRect(x: q.x - r, y: q.y - r, width: 2 * r, height: 2 * r))
    }

    // centre cell on top, in gold
    for (a, b, inner) in segments where inner {
        let q0 = project(a, yaw), q1 = project(b, yaw)
        ctx.setStrokeColor(red: GOLD.r, green: GOLD.g, blue: GOLD.b, alpha: fadeIn)
        ctx.setLineWidth(3.6)
        ctx.move(to: CGPoint(x: q0.x, y: q0.y))
        ctx.addLine(to: CGPoint(x: q1.x, y: q1.y))
        ctx.strokePath()
    }

    // query point
    ctx.setFillColor(red: 1, green: 1, blue: 1, alpha: fadeIn)
    ctx.fillEllipse(in: CGRect(x: qc.x - 8, y: qc.y - 8, width: 16, height: 16))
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
