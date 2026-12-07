// The brightness pass (src/bin/play_brightness.rs, #509): the 3D view's picture with every colour
// channel's stored (sRGB) value raised to an exponent, 1 / gamma, as a video output's gamma ramp
// moves the frame buffer's values (the console's FUN_00067d90 builds one): black and white stay,
// the middle goes up or down. The picture is in the frame buffer's values as the console's
// combiners take them; the target is sRGB, so the pass reads linear, goes to the stored values
// the way glare.wgsl does, and writes linear back for the target to store again.

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

// play_brightness.rs `Brightness`
struct Brightness {
    // x: the exponent
    curve: vec4<f32>,
}

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var<uniform> brightness: Brightness;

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

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let here = textureLoad(picture, vec2<i32>(in.position.xy), 0);
    let stored = clamp(to_gamma(here.rgb), vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(to_linear(pow(stored, vec3<f32>(brightness.curve.x))), here.a);
}
