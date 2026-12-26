// The halo of an own model's engine (src/engine_glow.rs, #1022): the glare of its light, as a camera
// has it, added to the picture. Reloaded's own: the game has nothing like it.
//
// It isn't a picture on a card. Each pixel is given light by how far it looks past the middle of
// what's to be seen of the nozzle's disc of light, so the halo is round and has the light in its
// middle from wherever it's seen, and it has no edge. From far off it's made wider, as a camera's
// glare is (`shares.w`).
//
// It's held to be where a pixel's line of sight goes through the plane of the nozzle's rim, or on the
// eye's side of that plane. So what stands in front of the nozzle hides it, and the ship's own walls
// round the nozzle, all of them on the plane's other side, don't cut it off at a line. From that
// other side it isn't drawn at all.
//
// What's drawn is a box round it, its far sides (the eye may be inside it). Lengths are in the
// nozzle's radii, in the nozzle's own frame: the middle of its rim, x pointing out of it. The entity's
// place, turn and size are the nozzle's.

#import bevy_pbr::{
    mesh_functions::get_world_from_local,
    mesh_view_bindings::view,
    view_transformations::{position_world_to_clip, position_world_to_ndc},
}
#ifdef DISTANCE_FOG
#import bevy_pbr::mesh_view_bindings::fog
#endif

// engine_glow.rs `Numbers`
struct Halo {
    // rgb: its light at the disc's edge (linear); w: how far out that edge is, by how far the halo falls to
    // 1 / e in
    light: vec4<f32>,
    // xyz: how wide each of the bell curves it's made up of is (the standard deviation); w: how far out
    // the last of the halo is
    widths: vec4<f32>,
    // xyz: how much of each there is; w: the least that the halo's fall to 1 / e may measure in the
    // picture (by half the picture's height), to that fall near by
    shares: vec4<f32>,
    // x, y: the cosines, of the angle between the nozzle's axis and the way to the eye, at which it's
    // gone and at which it's whole; z: how far in from the rim the disc is; w: the disc's radius
    shape: vec4<f32>,
}
@group(2) @binding(0) var<uniform> halo: Halo;

// how far (radii) before the place it's held to be at it's tested against what's drawn there: the
// lines that end on the rim's plane would else be level with the rim itself (0.3 m, by eye)
const BEFORE: f32 = 0.03;

struct Corner {
    @builtin(instance_index) instance: u32,
    @location(0) position: vec3<f32>,
}

struct Sight {
    @builtin(position) clip: vec4<f32>,
    // the middle of the light that's to be seen, in the nozzle's frame
    @location(0) @interpolate(flat) middle: vec3<f32>,
    // the place on the box, and the eye, from there
    @location(1) at: vec3<f32>,
    @location(2) @interpolate(flat) eye: vec3<f32>,
    // how bright the halo is, seen from there
    @location(3) @interpolate(flat) strength: f32,
    // how much wider it is than near by
    @location(4) @interpolate(flat) wider: f32,
    @location(5) @interpolate(flat) instance: u32,
}

struct Drawn {
    @location(0) colour: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

@vertex
fn vertex(corner: Corner) -> Sight {
    let place = get_world_from_local(corner.instance);
    var out: Sight;
    out.instance = corner.instance;
    // (it's turned and made as large in every direction, so its columns take a place back)
    let turn = mat3x3<f32>(place[0].xyz, place[1].xyz, place[2].xyz);
    let eye = (view.world_position - place[3].xyz) * turn / dot(place[0].xyz, place[0].xyz);
    if eye.x <= 0.0 {
        // (from in front of the rim's plane there's nothing: all its corners in one place, out of the view)
        out.clip = vec4<f32>(2.0, 2.0, 0.0, 1.0);
        return out;
    }
    // the disc as the eye has it in the rim's plane: how far its middle is from the axis, and its radius; of
    // that the rim hides what's more than 1 out, and the middle of the rest is the halo's
    let nearer = 1.0 / (eye.x + halo.shape.z);
    let disc = eye.yz * halo.shape.z * nearer;
    let out_by = length(disc);
    let radius = halo.shape.w * eye.x * nearer;
    let middle = min(min(out_by, 0.5 * (out_by - radius + 1.0)), 1.0);
    out.middle = vec3<f32>(0.0, disc * middle / max(out_by, 1e-4));
    out.eye = eye - out.middle;
    out.wider = max(1.0, halo.shares.w * length(out.eye) / view.clip_from_view[1][1]);
    // (the 1: within a nozzle's radius of the rim it goes as the eye comes up to it)
    let facing = eye.x / sqrt(dot(eye, eye) + 1.0);
    out.strength = exp(halo.light.w / out.wider) * smoothstep(halo.shape.x, halo.shape.y, facing);
    out.at = corner.position * halo.widths.w * out.wider;
    out.clip = position_world_to_clip((place * vec4<f32>(out.middle + out.at, 1.0)).xyz);
    return out;
}

@fragment
fn fragment(in: Sight) -> Drawn {
    // the line of sight, by lengths from its point closest to the light's middle: small numbers however
    // far off the eye is
    let dir = normalize(in.at - in.eye);
    let ahead = -dot(in.eye, dir);
    let close = in.eye + dir * ahead;
    // how far past that middle it looks, where it goes through the plane there that faces the eye
    let past = length(in.eye) * length(close) / (max(ahead, 1e-4) * in.wider);
    let out_at = past / halo.widths.w;
    if ahead <= 0.0 || out_at >= 1.0 {
        discard;
    }
    let by = past / halo.widths.xyz;
    // (down to nothing where it ends)
    var light = dot(halo.shares.xyz, exp(-0.5 * by * by)) * (1.0 - smoothstep(0.5, 1.0, out_at)) * in.strength;
    // where it's held to be: as close to that middle as the line comes behind the rim's plane
    let at = select(0.0, min(0.0, -close.x / dir.x), dir.x < 0.0);
    let place = get_world_from_local(in.instance);
#ifdef DISTANCE_FOG
    // (a map's fog is linear: it takes from a light in it, and lays none of its own colour over it)
    let off = (at + ahead) * length(place[0].xyz);
    light *= 1.0 - fog.base_color.a * clamp((off - fog.be.x) / (fog.be.y - fog.be.x), 0.0, 1.0);
#endif
    var out: Drawn;
    // (an alpha of 0: added, and the picture's alpha, which holds the glare's keys, left as it is)
    out.colour = vec4<f32>(halo.light.rgb * light, 0.0);
    // it's hidden by what stands before that place
    let tested = in.middle + close + dir * max(at - BEFORE, BEFORE - ahead);
    out.depth = position_world_to_ndc((place * vec4<f32>(tested, 1.0)).xyz).z;
    return out;
}
