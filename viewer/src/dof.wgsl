// The screen's depth of field (#38): shader 0x1e of the renderer's stage 8 (FUN_000e7d40's composite
// FUN_000e5730). The game draws three copies of the picture — the frame, a half-size one and a
// quarter-size one, each a 2 x 2 box step of the one before — and one full-screen quad over the
// frame (SRC_ALPHA / INV_SRC_ALPHA) whose pixel shader picks the copy by the depth:
//
//   rgb   = 1/4 sharp + 1/2 half + 1/4 quarter
//   alpha = clamp(min(1, 64 (2S - 1) |t0.a - focus|) + bias, 0, 1)
//
// with t0.a the depth buffer's top 8 bits (the 24-bit depth surface bound as a texture and read as
// A8R8G8B8, so .a is bits 31..24: the depth's top byte), c0 = S (+0x117), c1 = the focus (+0x118)
// and c2 = (bias + 1) / 2 (+0x120). The shader compares BYTES, not metres (answers.md of #38,
// shader 0x3dfc90 decoded): the camera hands over S, the focus and the bias as bytes, the depth is
// the z-buffer's 8-bit value, and the combiner's constants are those bytes exactly, so in byte steps
// n = |depth byte - focus byte|
//
//   alpha = clamp(min(1, 64 (2S - 1) n / 255) + (2 bias_byte - 255) / 255, 0, 1),  S = S_byte / 255
//
// The min is the combiner's stage clamp (answers.md §11): stage 6 writes the slope term to r0 with a
// x4 output mapping, every general-combiner stage's register write is clamped to [-1, 1] (the NV2A's;
// xemu's psh.c emits clamp(..., -1.0, 1.0) for each), and stage 7 reads r0 back and adds the bias. So
// the slope saturates at 1 BEFORE the negative bias is added: at low health (2S - 1 = 0.6, 38.4 / 255
// a step) every pixel 7 or more steps from the focus, which is the whole far field, has the alpha
// 2 bias_byte / 255 whatever its distance, and in the scope (64 / 255 a step) n >= 4 is 254 / 255.
//
// The z-buffer's value of a surface d metres deep is the projection's own (FUN_0006ee30:
// m22 = far / (far - near), m23 = -near far / (far - near), m32 = 1):
//
//   z(d) = (1 - near / d) far / (far - near),  0 at the near plane, 1 at the far plane
//
// with the follow camera's clip planes (0.1 and 250 on most levels). The device's D24S8 depth is
// fixed point (MinZ 0, MaxZ 1: 0x3718c0 with the SetViewport at 0x6a815), so the texel's top byte
// is floor(z x 16777215) >> 16, and a cleared pixel (the sky, 1.0) reads 255. The camera's focus
// byte is trunc(255 z(focus)) (_ftol at 0x7151c): the two quantisers differ, as the game's do.
//
// Here the two copies are made by sampling the picture where four pixels meet (a bilinear tap on
// their corner is their 2 x 2 average) and where four 2 x 2 blocks meet, four taps: the same box
// steps without separate targets. The depth comes from bevy's reverse-Z depth texture
// (perspective_infinite_reverse_rh: the stored value is the camera's near / z, 0 where nothing was
// drawn), converted to metres and from there to the game's byte. The console blends its frame
// buffer's values (sRGB), and so does this pass (the picture read as sRGB, the result written back),
// as the scope view's does.

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

struct Dof {
    // c0: S as the byte the shader sees (0 draws nothing; 255 in the scope, 204 at low health)
    s_byte: f32,
    // c1: the focus, a depth byte
    focus_byte: f32,
    // c2: the bias, as the byte it's packed in: bias = bias_byte x 2 / 255 - 1
    bias_byte: f32,
    // the demo camera's near plane (m): bevy's depth texture's value is near / z
    cam_near: f32,
    // the game's follow camera's clip planes (m), which its z-buffer is built from
    near: f32,
    far: f32,
    // BF_DOF_VIEW: 0 the picture, 1 the blend's alpha as grey, 2 the depth byte as grey
    view: f32,
    // the picture's size in pixels (x, y), for the taps
    screen: vec4<f32>,
};

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var picture_sampler: sampler;
@group(0) @binding(2) var<uniform> dof: Dof;
#ifdef MULTISAMPLED
@group(0) @binding(3) var depth_texture: texture_depth_multisampled_2d;
#else
@group(0) @binding(3) var depth_texture: texture_depth_2d;
#endif

fn to_gamma(c: vec3<f32>) -> vec3<f32> {
    let lo = c * 12.92;
    let hi = 1.055 * pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(hi, lo, c <= vec3<f32>(0.0031308));
}

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    let lo = c / 12.92;
    let hi = pow((max(c, vec3<f32>(0.0)) + 0.055) / 1.055, vec3<f32>(2.4));
    return select(hi, lo, c <= vec3<f32>(0.04045));
}

// The picture at `uv`, in the frame buffer's values.
fn at(uv: vec2<f32>) -> vec3<f32> {
    return to_gamma(textureSample(picture, picture_sampler, uv).rgb);
}

// The z-buffer value of a surface z metres deep (the projection's: 0 at the near plane, 1 at the far
// plane, clamped as the game's clip planes are).
fn z_buffer(z: f32) -> f32 {
    return clamp((1.0 - dof.near / z) * dof.far / (dof.far - dof.near), 0.0, 1.0);
}

// The byte the game's shader reads for a depth texel: the top 8 bits of the 24-bit fixed-point z.
// `raw` is bevy's reverse-Z value (the camera's near / z); 0 is where nothing was drawn, the sky,
// which the game's cleared depth (1.0) reads 255 for.
fn depth_byte(raw: f32) -> f32 {
    if raw <= 0.0 {
        return 255.0;
    }
    return floor(floor(z_buffer(dof.cam_near / raw) * 16777215.0) / 65536.0);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let t = vec2<f32>(1.0 / dof.screen.x, 1.0 / dof.screen.y);
    let sharp = at(in.uv);
    // the half-size copy: a tap where four pixels meet is their 2 x 2 average
    let half = at(in.uv + vec2<f32>(0.5, 0.5) * t);
    // the quarter-size copy: four such blocks round it, the 4 x 4 box
    var quarter = vec3<f32>(0.0);
    for (var i = 0; i < 4; i++) {
        let o = vec2<f32>(1.0, 1.0) * t * vec2<f32>(select(-1.0, 1.0, (i & 1) == 0), select(-1.0, 1.0, (i & 2) == 0));
        quarter += at(in.uv + o);
    }
    quarter *= 0.25;
    let mixed = 0.25 * sharp + 0.5 * half + 0.25 * quarter;
    // the depth at this pixel (multisampled: sample 0, the same pixel the main pass's quad covers)
    let pixel = vec2<i32>(in.uv * dof.screen.xy);
    let byte = depth_byte(textureLoad(depth_texture, pixel, 0));
    // the shader's alpha: the steps from the focus byte, 64 (2S - 1) of the byte range each, saturated
    // at 1 (stage 6's register write is clamped), then the bias (stage 7: + (2 c2 - 1) =
    // 2 bias_byte / 255 - 1)
    let n = abs(byte - dof.focus_byte);
    let slope = min(1.0, 64.0 * (2.0 * dof.s_byte / 255.0 - 1.0) * n / 255.0);
    let alpha = clamp(slope + (2.0 * dof.bias_byte - 255.0) / 255.0, 0.0, 1.0);
    if dof.view > 1.5 {
        return vec4<f32>(to_linear(vec3<f32>(byte / 255.0)), 1.0);
    }
    if dof.view > 0.5 {
        return vec4<f32>(to_linear(vec3<f32>(alpha)), 1.0);
    }
    return vec4<f32>(to_linear(mix(sharp, mixed, alpha)), 1.0);
}
