// A piece of the HUD drawn from a list of shapes (#1036): src/bin/play_hud_shapes.rs, which has what each number is and where it came
// from. Each shape gives a point its distance from its edge, in the piece's own units, and the edge is a pixel wide whatever the picture's
// size, so the piece is as sharp at 2160 lines as at 480, and slides and turns without steps.

#import bevy_render::view::View
#import bevy_ui::ui_vertex_output::UiVertexOutput

// One shape (`Shape`): what it is and how it is painted (`form`: a FORM, a PAINT, a colour of `tints`), and its numbers by those.
struct Shape {
    at: vec4<f32>,
    size: vec4<f32>,
    look: vec4<f32>,
    // the box it is in with its glow: its middle, half its size
    round: vec4<f32>,
    form: vec4<u32>,
}

// A piece (`Sheet`): where a point of the picture is on it, how strong it is, its shapes, the colours.
struct Sheet {
    // from a point of the picture (x right and y down from its middle, 480 to its height, and 1) to the piece's plane (x and y by z)
    plane: mat3x3<f32>,
    // how strong the whole piece is, how many shapes it has, how its shapes are turned (radians), and over how much of `within` it ends
    info: vec4<f32>,
    // the part of the plane it is drawn on: left, top, right, bottom
    within: vec4<f32>,
    // the lines it ends at besides: a way on the plane, and how far that way it goes
    sides: array<vec4<f32>, 8>,
    tints: array<vec4<f32>, 24>,
    shapes: array<Shape, 72>,
}

@group(0) @binding(0) var<uniform> view: View;
@group(1) @binding(0) var<uniform> sheet: Sheet;
@group(1) @binding(1) var letters: texture_2d<f32>;
@group(1) @binding(2) var letters_sampler: sampler;

const LINE: u32 = 0u;
const BOX: u32 = 1u;
const LETTER: u32 = 2u;
const ARROW: u32 = 3u;
const BENT: u32 = 4u;
const FRAME: u32 = 5u;

const LIGHT: u32 = 0u;
const LIGHT_FRAME: u32 = 1u;
const INK: u32 = 2u;
const TEXT: u32 = 3u;
const PLATE: u32 = 4u;
const BAR: u32 = 5u;

// The colours' places in `tints` (play_hud_shapes.rs `TINTS`) that the frames are painted with.
const EDGE: u32 = 4u;
const EDGE_LIT: u32 = 5u;
const NAVY: u32 = 6u;
const BODY: u32 = 7u;
const LIP: u32 = 8u;
const PLATE_TOP: u32 = 9u;
const PLATE_LINE: u32 = 10u;
const TIP: u32 = 11u;
const BODY_FAR: u32 = 12u;
const CHANNEL: u32 = 19u;
// The stamina bar's fill, its first of four rows; a bar's own colour says which fill it has.
const STAMINA: u32 = 13u;

// How far from a letter's edge the sheet of letters goes, in the font's texels (play_hud_shapes.rs `PAD`).
const REACH: f32 = 8.0;

// A point's size on the piece (units a pixel), and what the shapes so far have made of the point: the light on the glass (how bright its
// lines and its glow are and their colours, how far it dims what is behind it), and the HUD's own paint (premultiplied), under its letters
// and over them.
var<private> px: f32;
var<private> core: f32 = 0.0;
var<private> core_tint: vec3<f32> = vec3<f32>(0.0);
var<private> glow: f32 = 0.0;
var<private> glow_tint: vec3<f32> = vec3<f32>(0.0);
var<private> dim: f32 = 0.0;
var<private> pane: f32 = 0.0;
var<private> under: vec4<f32> = vec4<f32>(0.0);
var<private> shade: f32 = 0.0;
var<private> ink: vec4<f32> = vec4<f32>(0.0);

// How much of the pixel is inside an edge `d` away (under 0 inside).
fn cover(d: f32) -> f32 {
    return clamp(0.5 - d / px, 0.0, 1.0);
}

// `top` painted over `below`, both premultiplied.
fn over(top: vec4<f32>, below: vec4<f32>) -> vec4<f32> {
    return top + below * (1.0 - top.a);
}

fn painted(tint: vec3<f32>, a: f32) -> vec4<f32> {
    return vec4<f32>(tint * a, a);
}

// The light of a shape whose edge is `d` away, `a` strong, its glow `g` of the usual and none past `reach` (a letter's distances go no further).
fn light(d: f32, a: f32, g: f32, reach: f32, tint: vec3<f32>) {
    let out = max(d, 0.0);
    let left = 1.0 - smoothstep(0.35 * reach, reach, out);
    let c = cover(d) * a;
    if c > core {
        core = c;
        core_tint = tint;
    }
    let far = out / 1.5;
    let l = exp(-far) * a * g * left;
    if l > glow {
        glow = l;
        glow_tint = tint;
    }
    // (a little way round it, and more in a rim close by, as the game's texts have a dark edge: against a bright sky it is that which is read)
    let near = out / 2.4;
    let rim = out / 0.9;
    dim = max(dim, (exp(-near * near) * 0.4 + exp(-rim * rim) * 0.6) * a * left);
}

// From a corner whose two sides are `a` and `b` away: round it outside, as a glow goes.
fn corner(a: f32, b: f32) -> f32 {
    return length(max(vec2<f32>(a, b), vec2<f32>(0.0))) + min(max(a, b), 0.0);
}

// From the line between two points, `half` wide to either side, its ends square; `dash` long pieces with `gap` between them (0: whole).
fn line(q: vec2<f32>, a: vec2<f32>, b: vec2<f32>, half: f32, dash: f32, gap: f32) -> f32 {
    let way = b - a;
    let long = max(length(way), 1e-4);
    let u = way / long;
    let v = q - a;
    let along = dot(v, u);
    var ends = abs(along - long * 0.5) - long * 0.5;
    if gap > 0.0 {
        let t = along - floor(along / (dash + gap)) * (dash + gap);
        ends = max(ends, min(max(-t, t - dash), dash + gap - t));
    }
    return corner(ends, abs(v.x * u.y - v.y * u.x) - half);
}

// From a box `half` to either side of `at`, its corners cut off by `cut` (top left, top right, bottom right, bottom left).
fn box(q: vec2<f32>, at: vec2<f32>, half: vec2<f32>, cut: vec4<f32>) -> f32 {
    let p = q - at;
    let c = vec4<f32>(-p.x - p.y, p.x - p.y, p.x + p.y, -p.x + p.y) - (half.x + half.y) + cut;
    let cuts = select(vec4<f32>(-1e3), c * 0.70710678, cut > vec4<f32>(0.0));
    return max(corner(abs(p.x) - half.x, abs(p.y) - half.y), max(max(cuts.x, cuts.y), max(cuts.z, cuts.w)));
}

// From a letter: its cell on the sheet of letters (`size`: left, top, width, height; four texels to one of the font's, which hold how far
// they are from its edge, 0 to 1 for 2 of the font's texels inside it to `REACH` outside) with its top left at `at.xy`, `at.z` units to a texel of
// the font.
fn letter(q: vec2<f32>, at: vec4<f32>, size: vec4<f32>) -> f32 {
    let t = (q - at.xy) / at.z * 4.0;
    let on = clamp(t, vec2<f32>(0.5), size.zw - 0.5);
    let v = textureSampleLevel(letters, letters_sampler, (size.xy + on) / vec2<f32>(textureDimensions(letters)), 0.0).r;
    return (v * (REACH + 2.0) - 2.0 + length(t - on) * 0.25) * at.z;
}

// From an arrowhead with its point at `at.xy` pointing along `at.zw`, `long` long and `half` wide to either side at its foot.
fn arrow(q: vec2<f32>, at: vec4<f32>, long: f32, half: f32) -> f32 {
    let v = q - at.xy;
    let back = -dot(v, at.zw);
    let side = abs(v.x * at.w - v.y * at.z);
    let slope = length(vec2<f32>(long, half));
    return max((side * long - back * half) / slope, back - long);
}

// From the outline of the game's bar frame along a strip: `s` along it from its start (0 to `long`), `t` across it from its middle. `half`: its
// half width; `block` and `rise`: how long its end pieces are and how much further out they stand; `cut`: how much of the corner at its far
// end and `t` side is cut off.
fn frame(s: f32, t: f32, long: f32, half: f32, block: f32, rise: f32, cut: f32) -> f32 {
    let ends = abs(s - long * 0.5) - long * 0.5;
    let near = min(abs(s), abs(s - long)) - block;
    let high = abs(t) - half - rise;
    let blocks = max(corner(max(near, ends), high), (near + high + rise * 1.6) * 0.70710678);
    let d = min(corner(abs(t) - half, ends), blocks);
    return max(d, (s - long + t - half - rise + cut) * 0.70710678);
}

// That frame in the game's glass (`frame` has its measures). `inset`: how far in from the ends its channel is, and `open` the channel's half
// width; `share`: how much of the channel is filled (under 0: it is a pane of glass, with something else on it), and `rows` with what: the first
// of its four rows in `tints`. `a`: how strong it is.
fn bar(s: f32, t: f32, long: f32, half: f32, block: f32, rise: f32, cut: f32, inset: f32, open: f32, share: f32, rows: u32, a: f32) {
    let d = frame(s, t, long, half, block, rise, cut);
    if d > 9.0 {
        return;
    }
    // the shade under it, and its glass from the edge in: a line, a lit line, a dark one, its body, and the channel's lip
    let out = max(d, 0.0) / 2.2;
    under = over(painted(vec3<f32>(0.0), exp(-out) * 0.22 * a), under);
    let k = clamp(s / long, 0.0, 1.0);
    let across = clamp(0.5 - t / (2.0 * half), 0.0, 1.0);
    let channel = max(abs(t) - open, abs(s - long * 0.5) - long * 0.5 + inset);
    var c = sheet.tints[EDGE].rgb;
    c = mix(c, sheet.tints[EDGE_LIT].rgb, cover(d + 0.9));
    c = mix(c, sheet.tints[NAVY].rgb, cover(d + 1.9));
    let body = sheet.tints[BODY].rgb;
    let far = sheet.tints[BODY_FAR].rgb;
    c = mix(c, mix(body, far, k) * (0.86 + 0.3 * across), cover(d + 2.9));
    c = mix(c, sheet.tints[LIP].rgb, cover(channel - 1.0));
    c = mix(c, sheet.tints[CHANNEL].rgb, cover(channel));
    under = over(painted(c, cover(d) * 0.62 * a), under);
    if share >= 0.0 {
        let end = inset + (long - 2.0 * inset) * share;
        let fill = max(abs(t) - open + 0.15, max(inset - s, s - end));
        let row = clamp((t + open) / (2.0 * open), 0.0, 1.0) * 4.0;
        let i = u32(min(row, 3.0));
        let shine = mix(sheet.tints[rows + i].rgb, sheet.tints[rows + min(i + 1u, 3u)].rgb, fract(min(row, 3.999)));
        ink = over(painted(shine, cover(fill) * a), ink);
        if rows == STAMINA {
            let tip = max(abs(t) - open + 0.15, abs(s - end) - 0.6);
            // (none on an empty one)
            ink = over(painted(sheet.tints[TIP].rgb, cover(tip) * min(share * 50.0, 1.0) * 0.9 * a), ink);
        }
    }
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let from_middle = (in.position.xy - view.viewport.xy - view.viewport.zw * 0.5) * (480.0 / view.viewport.w);
    let h = sheet.plane * vec3<f32>(from_middle, 1.0);
    let p = h.xy / max(h.z, 1e-3);
    px = max(0.5 * (length(dpdx(p)) + length(dpdy(p))), 1e-3);
    if h.z <= 1e-3 {
        discard;
    }
    let turn = vec2<f32>(cos(sheet.info.z), sin(sheet.info.z));
    let q = vec2<f32>(p.x * turn.x + p.y * turn.y, p.y * turn.x - p.x * turn.y);
    let ends = clamp(min(p - sheet.within.xy, sheet.within.zw - p) / sheet.info.w, vec2<f32>(0.0), vec2<f32>(1.0));
    var inside = ends.x * ends.y * sheet.info.x;
    for (var i = 0u; i < 8u; i++) {
        inside *= cover(dot(p, sheet.sides[i].xy) - sheet.sides[i].z);
    }
    if inside <= 0.0 {
        discard;
    }
    let count = u32(sheet.info.y);
    for (var i = 0u; i < count; i++) {
        // (most shapes are nowhere near the point, and a letter costs a look at the sheet)
        let near = sheet.shapes[i].round;
        if any(abs(q - near.xy) > near.zw) {
            continue;
        }
        let shape = sheet.shapes[i];
        let kind = shape.form.x;
        let paint = shape.form.y;
        let tint = sheet.tints[shape.form.z].rgb;
        var a = shape.look.x;
        if shape.look.z > shape.look.y {
            a *= clamp((q.y - shape.look.y) / 1.4, 0.0, 1.0) * clamp((shape.look.z - q.y) / 1.4, 0.0, 1.0);
            if a <= 0.0 {
                continue;
            }
        }
        if paint == BAR {
            if kind == BENT {
                let v = q - shape.at.xy;
                let round = atan2(-v.y, v.x * shape.at.w) + shape.size.x * 0.5;
                bar(round * shape.at.z, length(v) - shape.at.z, shape.size.x * shape.at.z, shape.size.y, 10.5, 1.8, 6.0, 8.0, shape.size.z, shape.look.w, shape.form.z, a);
            } else {
                bar(q.x - shape.at.x + shape.at.z, q.y - shape.at.y, 2.0 * shape.at.z, shape.at.w, shape.size.x, 1.6, shape.size.y, shape.size.z, shape.size.w, shape.look.w, shape.form.z, a);
            }
            continue;
        }
        var d: f32;
        switch kind {
            case LINE: { d = line(q, shape.at.xy, shape.at.zw, shape.size.x, shape.size.y, shape.size.z); }
            case BOX: { d = box(q, shape.at.xy, shape.at.zw, shape.size); }
            case LETTER: { d = letter(q, shape.at, shape.size); }
            case FRAME: { d = frame(q.x - shape.at.x + shape.at.z, q.y - shape.at.y, 2.0 * shape.at.z, shape.at.w, shape.size.x, shape.size.y, shape.size.z); }
            default: { d = arrow(q, shape.at, shape.size.x, shape.size.y); }
        }
        switch paint {
            case LIGHT: { light(d, a, shape.look.w, select(1e3, REACH * shape.at.z, kind == LETTER), tint); }
            case LIGHT_FRAME: {
                // what is under it is cut out, with a little room round it; its dark pane, its frame, and the fine line inside that (`look.w`)
                let left = 1.0 - cover(d - 1.2) * a;
                core *= left;
                glow *= left;
                dim *= left;
                pane = max(pane, cover(d) * 0.42 * a);
                light(abs(d + 0.5) - 0.55, a, 1.0, 1e3, tint);
                light(abs(d + 2.3) - 0.22, 0.34 * a * shape.look.w, 0.3, 1e3, tint);
            }
            case INK: { ink = over(painted(tint, cover(d) * a), ink); }
            case TEXT: {
                // the game's text: a dark edge round it, and its shadow down and to the right
                let e = shape.look.w;
                let below = letter(q - vec2<f32>(1.5 * e), shape.at, shape.size);
                shade = max(shade, max(cover(d - e), cover(below)) * 0.85 * a);
                ink = over(painted(tint, cover(d) * a), ink);
            }
            default: {
                // a plate of the weapon panel's glass: blue, thinner toward its foot, a lit line round it, brightest along its top
                let v = clamp((q.y - shape.at.y) / (2.0 * shape.at.w) + 0.5, 0.0, 1.0);
                let c = cover(d) * a;
                under = over(painted(mix(sheet.tints[PLATE_TOP].rgb, sheet.tints[NAVY].rgb, v * 0.8), c * (0.62 - 0.35 * v)), under);
                let rim = clamp(1.0 - (-d - 0.5) / px, 0.0, 1.0) * c;
                under = over(painted(sheet.tints[PLATE_LINE].rgb, rim * (0.9 - 0.44 * v)), under);
            }
        }
    }
    var out = over(painted(vec3<f32>(0.0), shade * (1.0 - ink.a)), under);
    out = over(ink, out);
    out = over(painted(vec3<f32>(0.0), max(dim, pane)), out);
    let strong = min(core * 0.93, 1.0);
    out = over(painted(core_tint, strong), out);
    out = vec4<f32>(out.rgb + glow_tint * glow * 0.17 * (1.0 - core), out.a);
    return out * inside;
}
