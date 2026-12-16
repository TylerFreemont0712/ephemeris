// Full-screen pass: stars, the Sun, ray-traced planets and single-scattering atmospheres.
// Planets are exact spheres intersected per pixel, so they stay perfectly round and
// crack-free from orbit down to the launch pad, with no mesh LOD to manage.

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> VsOut {
    var p = array<vec2<f32>, 3>(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0));
    var o: VsOut;
    o.pos = vec4<f32>(p[i], 0.0, 1.0);
    o.ndc = p[i];
    return o;
}

struct FsOut {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
};

fn hash3(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.3183099 + vec3<f32>(0.71, 0.113, 0.419));
    q = q * 17.0;
    return fract(q.x * q.y * q.z * (q.x + q.y + q.z));
}

fn noise3(x: vec3<f32>) -> f32 {
    let i = floor(x);
    let f = fract(x);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(mix(hash3(i), hash3(i + vec3<f32>(1.0, 0.0, 0.0)), u.x),
            mix(hash3(i + vec3<f32>(0.0, 1.0, 0.0)), hash3(i + vec3<f32>(1.0, 1.0, 0.0)), u.x), u.y),
        mix(mix(hash3(i + vec3<f32>(0.0, 0.0, 1.0)), hash3(i + vec3<f32>(1.0, 0.0, 1.0)), u.x),
            mix(hash3(i + vec3<f32>(0.0, 1.0, 1.0)), hash3(i + vec3<f32>(1.0, 1.0, 1.0)), u.x), u.y),
        u.z);
}

fn fbm(p: vec3<f32>, octaves: i32) -> f32 {
    var a = 0.5;
    var s = 0.0;
    var q = p;
    for (var i = 0; i < octaves; i = i + 1) {
        s = s + a * noise3(q);
        q = q * 2.03 + vec3<f32>(1.7, 9.2, 3.1);
        a = a * 0.5;
    }
    return s;
}

// Returns t of the nearest intersection in front of the camera, or -1.
// c2r2 = |c|^2 - r^2, precomputed in f64 on the CPU for precision near the surface.
fn hit_sphere(d: vec3<f32>, c: vec3<f32>, c2r2: f32) -> f32 {
    let b = dot(d, c);
    let disc = b * b - c2r2;
    if (disc < 0.0 || b <= 0.0 || c2r2 <= 0.0) {
        return -1.0;
    }
    // Numerically stable form of b - sqrt(disc).
    return c2r2 / (b + sqrt(disc));
}

fn surface_albedo(style: f32, base: vec3<f32>, nb: vec3<f32>, local_m: vec3<f32>, dist: f32) -> vec3<f32> {
    if (style < 1.5) {
        // Earth-like: oceans, continents, ice caps, cloud cover.
        let n = fbm(nb * 3.0, 8);
        let land = smoothstep(0.50, 0.53, n);
        let lat = abs(nb.z);
        let veg = fbm(nb * 9.0 + vec3<f32>(5.0), 5);
        var landc = mix(vec3<f32>(0.20, 0.32, 0.12), vec3<f32>(0.52, 0.45, 0.30), smoothstep(0.35, 0.7, veg));
        landc = mix(landc, vec3<f32>(0.58, 0.50, 0.34), smoothstep(0.15, 0.0, abs(lat - 0.4)) * 0.5);
        var c = mix(vec3<f32>(0.02, 0.07, 0.18), landc, land);
        // Fine detail when close to the ground (metre-scale coordinates).
        let near = clamp(1.0 - dist / 60000.0, 0.0, 1.0);
        if (near > 0.0) {
            let det = fbm(local_m / 350.0, 4) * 0.6 + fbm(local_m / 40.0, 3) * 0.4;
            c = c * mix(1.0, 0.75 + 0.5 * det, near);
        }
        c = mix(c, vec3<f32>(0.9, 0.92, 0.95), smoothstep(0.80, 0.86, lat + 0.05 * n));
        let cloud = smoothstep(0.55, 0.75, fbm(nb * 5.0 + vec3<f32>(0.0, 0.0, g.params.x * 0.00002), 6));
        return mix(c, vec3<f32>(0.95), cloud * 0.85 * clamp(dist / 20000.0, 0.0, 1.0));
    } else if (style < 2.5) {
        // Airless rock: maria and highlands.
        let n = fbm(nb * 4.0, 7);
        let mare = smoothstep(0.45, 0.4, fbm(nb * 1.5 + vec3<f32>(3.0), 4));
        return base * (0.7 + 0.5 * n) * mix(1.0, 0.65, mare);
    } else if (style < 3.5) {
        // Mars.
        let n = fbm(nb * 4.0, 7);
        var c = base * (0.65 + 0.6 * n);
        c = mix(c, vec3<f32>(0.9, 0.88, 0.85), smoothstep(0.88, 0.93, abs(nb.z)));
        return c;
    } else if (style < 4.5) {
        // Gas giant bands.
        let w = fbm(nb * 6.0, 5);
        let band = 0.5 + 0.5 * sin(nb.z * 28.0 + w * 3.0);
        return base * (0.75 + 0.35 * band);
    } else if (style < 5.5) {
        // Ice giant.
        return base * (0.9 + 0.1 * sin(nb.z * 12.0 + fbm(nb * 4.0, 4)));
    }
    // Cloud-covered.
    return base * (0.85 + 0.2 * fbm(nb * 5.0, 5));
}

struct Scatter {
    inscatter: vec3<f32>,
    transmit: vec3<f32>,
};

fn atmosphere(body: Body, d: vec3<f32>, t_max: f32, sun_dir: vec3<f32>) -> Scatter {
    var out: Scatter;
    out.inscatter = vec3<f32>(0.0);
    out.transmit = vec3<f32>(1.0);
    let c = body.center.xyz;
    let r = body.center.w;
    let ra = r + body.atmo.x;
    let b = dot(d, c);
    let cc = dot(c, c) - ra * ra;
    let disc = b * b - cc;
    if (disc < 0.0) {
        return out;
    }
    let sq = sqrt(disc);
    let t1 = b + sq;
    if (t1 <= 0.0) {
        return out;
    }
    let t0 = max(b - sq, 0.0);
    let t_end = min(t1, t_max);
    if (t_end <= t0) {
        return out;
    }
    let dens = body.atmo.y;
    let beta_r = vec3<f32>(5.8e-6, 13.5e-6, 33.1e-6) * body.tint.xyz * dens;
    let beta_m = vec3<f32>(21e-6) * dens;
    let hr = 8000.0;
    let hm = 1200.0;
    let steps = 16;
    let ds = (t_end - t0) / f32(steps);
    var od_r = 0.0;
    var od_m = 0.0;
    var sum_r = vec3<f32>(0.0);
    var sum_m = vec3<f32>(0.0);
    let mu = dot(d, sun_dir);
    let phase_r = 3.0 / (16.0 * 3.14159) * (1.0 + mu * mu);
    let gm = 0.76;
    let phase_m = 3.0 / (8.0 * 3.14159) * ((1.0 - gm * gm) * (1.0 + mu * mu)) /
        ((2.0 + gm * gm) * pow(1.0 + gm * gm - 2.0 * gm * mu, 1.5));
    for (var i = 0; i < steps; i = i + 1) {
        let t = t0 + (f32(i) + 0.5) * ds;
        let p = d * t - c;
        let h = length(p) - r;
        let dr = exp(-h / hr) * ds;
        let dm = exp(-h / hm) * ds;
        od_r = od_r + dr;
        od_m = od_m + dm;
        // Is this sample in the planet's shadow?
        let pb = dot(p, sun_dir);
        let perp = length(p - sun_dir * pb);
        if (pb < 0.0 && perp < r) {
            continue;
        }
        let c2 = dot(p, p) - ra * ra;
        let s_end = -pb + sqrt(max(pb * pb - c2, 0.0));
        let ls = s_end / 6.0;
        var lr = 0.0;
        var lm = 0.0;
        for (var j = 0; j < 6; j = j + 1) {
            let q = p + sun_dir * ((f32(j) + 0.5) * ls);
            let hq = max(length(q) - r, 0.0);
            lr = lr + exp(-hq / hr) * ls;
            lm = lm + exp(-hq / hm) * ls;
        }
        let tau = beta_r * (od_r + lr) + beta_m * 1.1 * (od_m + lm);
        let attn = exp(-tau);
        sum_r = sum_r + attn * dr;
        sum_m = sum_m + attn * dm;
    }
    out.inscatter = (sum_r * beta_r * phase_r + sum_m * beta_m * phase_m) * 22.0;
    out.transmit = exp(-(beta_r * od_r + beta_m * 1.1 * od_m));
    return out;
}

@fragment
fn fs_main(in: VsOut) -> FsOut {
    let hp = g.inv_view_proj * vec4<f32>(in.ndc, 1.0, 1.0);
    let d = normalize(hp.xyz / hp.w);
    let sun_dir = normalize(g.sun.xyz);
    let nb = i32(g.params.z);

    var best_t = 1e30;
    var best = -1;
    for (var i = 0; i < nb; i = i + 1) {
        let b = g.bodies[i];
        let t = hit_sphere(d, b.center.xyz, b.atmo.w);
        if (t > 0.0 && t < best_t) {
            best_t = t;
            best = i;
        }
    }

    // Background: stars (faded by any bright sky later).
    var col = vec3<f32>(0.0);
    let cell = floor(d * 220.0);
    let h = hash3(cell);
    if (h > 0.9965) {
        let center = (cell + vec3<f32>(0.5)) / 220.0;
        let k = smoothstep(0.0022, 0.0, length(normalize(center) - d));
        col = vec3<f32>(0.6 + 0.4 * hash3(cell + 3.1), 0.7, 0.6 + 0.4 * hash3(cell + 7.7)) * k * (h - 0.9965) * 900.0;
    }
    // Sun glow (the disc itself is the Sun body).
    let sd = max(dot(d, sun_dir), 0.0);
    col = col + vec3<f32>(1.0, 0.85, 0.6) * (pow(sd, 4000.0) * 6.0 + pow(sd, 200.0) * 0.15);

    var out: FsOut;
    out.depth = 0.0;
    if (best >= 0) {
        let b = g.bodies[best];
        let p = d * best_t;
        let n = normalize(p - b.center.xyz);
        let rot = mat3x3<f32>(b.rx.xyz, b.ry.xyz, b.rz.xyz);
        let nbf = transpose(rot) * n;
        let style = b.color.w;
        if (style < 0.5) {
            col = b.color.xyz * 40.0;
        } else {
            let local_m = nbf * b.center.w;
            let albedo = surface_albedo(style, b.color.xyz, nbf, local_m, best_t);
            let l = normalize(g.sun.xyz - p);
            let diff = max(dot(n, l), 0.0);
            col = albedo * (diff * 2.2 + 0.004);
        }
        let view_z = best_t * dot(d, g.cam_fwd.xyz);
        out.depth = clamp(g.cam_fwd.w / view_z, 0.0, 1.0);
    }

    for (var i = 0; i < nb; i = i + 1) {
        let b = g.bodies[i];
        if (b.atmo.x > 0.0) {
            var tmax = 1e30;
            if (best == i) {
                tmax = best_t;
            }
            let s = atmosphere(b, d, tmax, normalize(g.sun.xyz - b.center.xyz));
            col = col * s.transmit + s.inscatter;
        }
    }

    out.color = vec4<f32>(tonemap(col), 1.0);
    return out;
}
