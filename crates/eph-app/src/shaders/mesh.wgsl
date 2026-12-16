// Lit vessel / ground-structure meshes, instanced. tint.w > 0.5 marks emissive (plumes).

struct VIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
    @location(3) m0: vec4<f32>,
    @location(4) m1: vec4<f32>,
    @location(5) m2: vec4<f32>,
    @location(6) m3: vec4<f32>,
    @location(7) tint: vec4<f32>,
};

struct VOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) tint: vec4<f32>,
    @location(3) world: vec3<f32>,
};

@vertex
fn vs_main(v: VIn) -> VOut {
    let model = mat4x4<f32>(v.m0, v.m1, v.m2, v.m3);
    let w = model * vec4<f32>(v.pos, 1.0);
    var o: VOut;
    o.pos = g.view_proj * w;
    o.normal = normalize((model * vec4<f32>(v.normal, 0.0)).xyz);
    o.color = v.color;
    o.tint = v.tint;
    o.world = w.xyz;
    return o;
}

@fragment
fn fs_main(in: VOut) -> @location(0) vec4<f32> {
    if (in.tint.w > 0.5) {
        return vec4<f32>(tonemap(in.color * in.tint.xyz), 1.0);
    }
    var n = normalize(in.normal);
    let view = normalize(-in.world);
    if (dot(n, view) < 0.0) {
        n = -n;
    }
    let l = normalize(g.light.xyz);
    let vis = g.light.w;
    let diff = max(dot(n, l), 0.0) * vis;
    let hlf = normalize(l + view);
    let spec = pow(max(dot(n, hlf), 0.0), 48.0) * 0.4 * vis;
    let albedo = in.color * in.tint.xyz;
    let c = albedo * (diff * 2.4 + 0.035) + vec3<f32>(spec);
    return vec4<f32>(tonemap(c), 1.0);
}

@fragment
fn fs_additive(in: VOut) -> @location(0) vec4<f32> {
    let c = in.color * in.tint.xyz;
    return vec4<f32>(tonemap(c), 1.0);
}
