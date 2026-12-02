// SPDX-License-Identifier: MPL-2.0
// 2D puppet parts (ADR 0029): textured meshes rendered premultiplied into
// the layer's own target, with stencil masks, then un-premultiplied for the
// layer compositor (which expects straight alpha).
struct In {
    @location(0) position: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
};
struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
};
struct BackdropOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) @interpolate(flat) region: vec4<u32>,
    @location(3) @interpolate(flat) cell: u32,
};
@group(1) @binding(0) var backdrop: texture_2d<f32>;
// A covered part uses slot 1 for coverage. A destination-reading part uses
// slot 1 for the colour snapshot, and slot 2 for the independent coverage.
@group(2) @binding(0) var destination_coverage: texture_2d<f32>;
@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var image_sampler: sampler;

// Stored-channel layers reproduce the legacy sampler and colour blend before
// the final sRGB presentation. Alpha is coverage in either profile.
override stored_channels: bool = false;
override invert_coverage: bool = false;
fn stored_tap(pixel: vec2<i32>, size: vec2<i32>) -> vec4<f32> {
    let c = textureLoad(image, clamp(pixel, vec2<i32>(0), size - 1), 0);
    let rgb = select(1.055 * pow(c.rgb, vec3<f32>(1.0 / 2.4)) - 0.055,
                     c.rgb * 12.92, c.rgb <= vec3<f32>(0.0031308));
    return vec4<f32>(rgb, c.a);
}
fn part_sample(uv: vec2<f32>) -> vec4<f32> {
    if !stored_channels { return textureSampleLevel(image, image_sampler, uv, 0.0); }
    let size = vec2<i32>(textureDimensions(image, 0));
    let pixel = uv * vec2<f32>(size) - 0.5;
    let base = vec2<i32>(floor(pixel));
    let f = fract(pixel);
    return mix(mix(stored_tap(base, size), stored_tap(base + vec2<i32>(1, 0), size), f.x),
               mix(stored_tap(base + vec2<i32>(0, 1), size), stored_tap(base + vec2<i32>(1), size), f.x), f.y);
}
@vertex fn vs_part(i: In) -> Out {
    var o: Out;
    o.position = vec4<f32>(i.position, 0.0, 1.0);
    o.uv = i.uv;
    o.color = i.color;
    return o;
}
@fragment fn fs_part(i: Out) -> @location(0) vec4<f32> {
    let c = part_sample(i.uv) * i.color;
    return vec4<f32>(c.rgb * c.a, c.a);
}
fn mask_factor(value: f32) -> f32 {
    return select(value, 1.0 - value, invert_coverage);
}
@fragment fn fs_covered(i: Out) -> @location(0) vec4<f32> {
    let c = part_sample(i.uv) * i.color;
    let alpha = c.a * mask_factor(textureLoad(backdrop, vec2<i32>(i.position.xy), 0).r);
    return vec4<f32>(c.rgb * alpha, alpha);
}
@vertex fn vs_backdrop(i: In, @location(3) region: vec4<u32>, @location(4) cell: u32) -> BackdropOut {
    return BackdropOut(vec4<f32>(i.position, 0.0, 1.0), i.uv, i.color, region, cell);
}
override destination_effect: u32 = 0u;
fn composite_destination(i: BackdropOut, src: vec4<f32>, dst: vec4<f32>, coverage: f32) -> vec4<f32> {
    var effected = min(src.rgb * dst.a, dst.rgb);
    if destination_effect == 1u {
        effected = min(vec3<f32>(1.0), dst.rgb / max(vec3<f32>(1e-21), 1.0 - src.rgb));
    } else if destination_effect == 2u || destination_effect == 3u {
        let selector = select(dst.rgb, src.rgb, destination_effect == 3u);
        effected = select(2.0 * src.rgb * dst.rgb,
                          1.0 - 2.0 * (1.0 - src.rgb) * (1.0 - dst.rgb),
                          selector >= vec3<f32>(0.5));
    } else if destination_effect == 4u {
        let local = vec2<u32>(i.position.xy) - i.region.xy;
        let center = min(local / i.cell * i.cell + i.cell / 2u, i.region.zw - 1u);
        effected = textureLoad(backdrop, vec2<i32>(center), 0).rgb;
    }
    return vec4<f32>(mix(dst.rgb, effected, src.a * coverage), dst.a);
}
@fragment fn fs_destination(i: BackdropOut) -> @location(0) vec4<f32> {
    let src = part_sample(i.uv) * i.color;
    let dst = textureLoad(backdrop, vec2<i32>(i.position.xy) - vec2<i32>(i.region.xy), 0);
    return composite_destination(i, src, dst, 1.0);
}
@fragment fn fs_destination_covered(i: BackdropOut) -> @location(0) vec4<f32> {
    let src = part_sample(i.uv) * i.color;
    let dst = textureLoad(backdrop, vec2<i32>(i.position.xy) - vec2<i32>(i.region.xy), 0);
    let coverage = mask_factor(textureLoad(destination_coverage, vec2<i32>(i.position.xy), 0).r);
    return composite_destination(i, src, dst, coverage);
}
@fragment fn fs_coverage(i: Out) -> @location(0) vec4<f32> {
    let alpha = textureSample(image, image_sampler, i.uv).a * i.color.a;
    return vec4<f32>(alpha);
}
// Mask coverage: stencil only, where the mask part is substantially opaque.
@fragment fn fs_mask(i: Out) -> @location(0) vec4<f32> {
    let a = textureSample(image, image_sampler, i.uv).a * i.color.a;
    if a < 0.5 {
        discard;
    }
    return vec4<f32>(0.0);
}

@vertex fn vs_full(@builtin(vertex_index) v: u32) -> Out {
    let p = vec2<f32>(f32((v << 1u) & 2u), f32(v & 2u));
    var o: Out;
    o.position = vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
    o.uv = vec2<f32>(p.x, 1.0 - p.y);
    o.color = vec4<f32>(1.0);
    return o;
}
@fragment fn fs_unpremultiply(i: Out) -> @location(0) vec4<f32> {
    let c = textureLoad(image, vec2<i32>(i.position.xy), 0);
    if c.a <= 1e-5 {
        return vec4<f32>(0.0);
    }
    let rgb = c.rgb / c.a;
    if stored_channels {
        let v = clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0));
        return vec4<f32>(select(pow((v + 0.055) / 1.055, vec3<f32>(2.4)), v / 12.92, v <= vec3<f32>(0.04045)), c.a);
    }
    return vec4<f32>(rgb, c.a);
}
