// One pixel shader per scene. To add one: write it here, list it in build.rs and in SCENES (main.rs).
cbuffer Frame : register(b0) { float2 res; float time; float pad; };

float4 vs_main(uint id : SV_VertexID) : SV_Position {
    float2 p = float2((id << 1) & 2, id & 2);
    return float4(p * float2(2, -2) + float2(-1, 1), 0, 1);
}

float hash(float2 p) {
    float3 q = frac(p.xyx * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return frac((q.x + q.y) * q.z);
}
float noise(float2 p) {
    float2 i = floor(p), f = frac(p);
    f = f * f * (3 - 2 * f);
    return lerp(lerp(hash(i), hash(i + float2(1, 0)), f.x),
                lerp(hash(i + float2(0, 1)), hash(i + float2(1, 1)), f.x), f.y);
}
float fbm(float2 p) {
    float v = 0, a = 0.5;
    [unroll] for (int i = 0; i < 4; i++) { v += a * noise(p); p = p * 2.03 + 17.1; a *= 0.5; }
    return v;
}
// Half a colour step of noise hides banding in the dark gradients.
float4 finish(float3 c, float2 px) {
    return float4(saturate(c) + (hash(px) - 0.5) / 255.0, 1);
}

// ---- the name in the scenery ----
// Written by name.rs: 0.5 on the edge of the letters, more inside. Empty if no name is set.
Texture2D<float> letters : register(t2);
Texture2D<float> signature : register(t3);      // "by ..." in handwriting
Texture2D<float> apart : register(t4);          // the letters one by one, each in a cell of 160 by 128
SamplerState smooth_ : register(s0);

// Distance from p to the letters, negative inside. They are centred on `at`, `h` tall, and shrink to fit `widest`.
float text_at(Texture2D<float> text, float2 p, float2 at, float h, float widest) {
    float w, tall;
    text.GetDimensions(w, tall);
    if (w < 1) return 1;
    h = min(h, widest * 64 / max(w - 64, 1));
    float2 t = (p - at) / h * 64, out_ = max(abs(t) - float2(w, tall) * 0.5, 0);
    return (0.5 - text.SampleLevel(smooth_, t / float2(w, tall) + 0.5, 0) + length(out_) / 64) * h;
}
float name_at(float2 p, float2 at, float h, float widest) { return text_at(letters, p, at, h, widest); }
// `pad` is 1 when the name begins with S. Some scenes then bend their own pattern into that shape.
// Distance to the middle line of an S made of two arcs of radius r. `along` runs from 0 at its top end to 1.
float s_half(float2 q, float r, out float along) {
    const float END = -0.45;                                       // where the pen starts, in radians
    float2 t = q + float2(0, r);
    float a = atan2(t.y, t.x), tip = length(t - r * float2(cos(END), sin(END)));
    bool open_ = a > END && a < 1.5708;                            // the side where the arc is missing
    along = open_ ? (length(q) < tip ? 0.5 : 0) : saturate((END - (a > 0 ? a - 6.2832 : a)) / (END + 4.7124)) * 0.5;
    return open_ ? min(tip, length(q)) : abs(length(t) - r);
}
float s_line(float2 q, float r, out float along) {
    float u, v, d = s_half(q, r, u), e = s_half(-q, r, v);         // the lower half is the upper one turned round
    along = d < e ? u : 1 - v;
    return min(d, e);
}
float2 s_point(float u, float r) {
    float side = u > 0.5 ? -1 : 1, a = -0.45 - (side > 0 ? u : 1 - u) * 2 * 4.2624;
    return side * (r * float2(cos(a), sin(a)) - float2(0, r));
}
float ink_(float d) { return smoothstep(0.75, -0.75, d * res.y); }

float3 stars(float2 p) {
    float2 g = p * 70, id = floor(g);
    float r = hash(id);
    float2 c = float2(hash(id + 7.3), hash(id + 3.1)) * 0.7 + 0.15;
    float d = length(frac(g) - c);
    float tw = 0.65 + 0.35 * sin(time * (0.6 + r * 9 % 1.5) + r * 400);
    return step(0.90, r) * smoothstep(0.13, 0.0, d) * tw * (0.4 + 6 * (r - 0.9)) * float3(0.85, 0.92, 1);
}

float3 aurora_sky(float2 p) {            // p.y: 0 at the top, 1 at the bottom
    float3 c = lerp(float3(0.008, 0.012, 0.045), float3(0.02, 0.09, 0.13), smoothstep(0, 0.8, p.y));
    c += stars(p) * smoothstep(0.75, 0.3, p.y);
    [loop] for (int i = 0; i < 3; i++) {
        float t = time * (0.016 + 0.005 * i);
        float x = p.x * (0.9 + 0.35 * i) + i * 9.7;
        float warp = fbm(float2(x * 1.3 + t, t * 1.4 + i));
        float base = 0.60 - 0.11 * i + 0.26 * (warp - 0.5) + 0.03 * sin(x * 5 + time * 0.12);
        float h = base - p.y;            // height above the curtain's lower edge
        [branch] if (h < -0.015) continue;
        float rays = 0.45 + 0.55 * noise(float2(x * 16 + warp * 9, time * 0.22 + i * 5));
        float body = smoothstep(-0.015, 0.035, h) * exp(-max(h, 0) * (4.2 + 3.5 * rays));
        float patchy = smoothstep(0.25, 0.7, noise(float2(x * 1.1 - t * 2, i * 3.3 + t)));
        float3 col = lerp(float3(0.10, 0.95, 0.52), float3(0.42, 0.20, 0.85), smoothstep(0.02, 0.36, h));
        c += col * body * rays * patchy * (0.75 - 0.15 * i) * (pad > 0 ? 0.30 : 1);
    }
    // one long curtain folded into an S, its light trailing upwards
    [branch] if (pad > 0 && p.y < 0.68 && abs(p.x - 0.60 * res.x / res.y) < 0.38) {
        float2 q = p - float2(0.60 * res.x / res.y, 0.40);
        q += float2(noise(float2(p.y * 5, time * 0.05)) - 0.5, noise(float2(p.x * 3.5 + 4, time * 0.06)) - 0.5) * float2(0.10, 0.055);
        float glow = 0, high = 0, along;
        [unroll] for (int k = 0; k < 12; k++) {
            float d = s_line((q + float2(0, k * 0.0125)) / float2(2.1, 1), 0.105, along) / (0.0125 + 0.0012 * k);
            float g = exp(-d * d) * exp(-k * 0.22) * smoothstep(0, 0.12, along) * smoothstep(1, 0.86, along);
            glow += g; high += g * k;
        }
        float ray = 0.45 + 0.55 * noise(float2(p.x * 42 + 3 * noise(p * 6), time * 0.25));
        float3 col = lerp(float3(0.12, 1.0, 0.55), float3(0.42, 0.24, 0.90), saturate(high / (glow + 0.05) / 8));
        c += col * glow * ray * 0.30;
    }
    return c;
}

float4 aurora(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy / res.y;
    float shore = 0.80;
    float2 q = p;
    float water = step(shore, p.y);
    if (water > 0) {
        float d = p.y - shore;
        q.y = shore - d * 1.6;
        q.x += (noise(float2(p.x * 9, d * 110 - time * 0.5)) - 0.5) * (0.012 + d * 0.12);
    }
    float far_ridge  = 0.70 - 0.13 * fbm(float2(q.x * 2.6 + 4, 1));
    float near_ridge = 0.785 - 0.12 * fbm(float2(q.x * 4.3 + 31, 8));
    float aa = 1.5 / res.y;
    float3 c = 0;
    // The mountains hide much of the sky; skipping it there saves GPU time.
    [branch] if (q.y < far_ridge + aa && q.y < near_ridge + aa) c = aurora_sky(q);
    c = lerp(c, float3(0.016, 0.045, 0.070), smoothstep(-aa, aa, q.y - far_ridge));
    c = lerp(c, float3(0.005, 0.014, 0.026), smoothstep(-aa, aa, q.y - near_ridge));
    if (water > 0) c = c * 0.62 + float3(0.002, 0.010, 0.018);
    return finish(c, pos.xy);
}

float4 silk(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy / res.y * 1.15;
    float t = time * 0.045;
    float2 a = float2(fbm(p + t), fbm(p + float2(5.2, 1.3) - t));
    float2 b = float2(fbm(p + 2.2 * a + float2(1.7, 9.2) + t * 0.7), fbm(p + 2.2 * a + float2(8.3, 2.8)));
    float f = fbm(p + 2.4 * b);
    float3 c = lerp(float3(0.020, 0.025, 0.085), float3(0.07, 0.20, 0.42), smoothstep(0.2, 0.7, f));
    c = lerp(c, float3(0.50, 0.16, 0.46), smoothstep(0.38, 0.85, b.x) * 0.8);
    c = lerp(c, float3(0.95, 0.52, 0.34), smoothstep(0.52, 0.9, a.y * f * 2.2) * 0.65);
    c *= 0.55 + 0.75 * f;
    // one broad fold wanders through the cloth as an S
    [branch] if (pad > 0) {
        float along;
        float2 q = (p / 1.15 - float2(0.56 * res.x / res.y, 0.52) + (b - 0.5) * 0.22) / float2(1.45, 1);
        float d = s_line(q, 0.185, along), ends = smoothstep(0, 0.10, along) * smoothstep(1, 0.90, along);
        float fold = exp(-d * d * 420) * ends, dip = exp(-(d - 0.085) * (d - 0.085) * 700) * ends;
        c = lerp(c, lerp(float3(0.80, 0.42, 0.42), float3(1.0, 0.66, 0.48), a.x), fold * 0.38) * (1 - 0.20 * dip);
    }
    return finish(c, pos.xy);
}

float4 sunset(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy / res.y;
    float mid = 0.5 * res.x / res.y;
    float3 c = lerp(float3(0.10, 0.08, 0.26), float3(0.72, 0.27, 0.34), smoothstep(0.0, 0.42, p.y));
    c = lerp(c, float3(1.0, 0.62, 0.34), smoothstep(0.34, 0.62, p.y));
    c += stars(p) * smoothstep(0.25, 0.0, p.y) * 0.7;
    float d = length(p - float2(mid, 0.47));
    c += float3(1.0, 0.50, 0.22) * exp(-d * 5.5) * 0.55;
    c = lerp(c, float3(1.0, 0.90, 0.68), smoothstep(0.092, 0.089, d));
    float cl = fbm(float2(p.x * 1.6 + time * 0.012, p.y * 9 + time * 0.004));
    c = lerp(c, float3(0.95, 0.48, 0.42), smoothstep(0.52, 0.82, cl) * smoothstep(0.55, 0.25, p.y) * 0.55);
    float aa = 1.5 / res.y;
    [unroll] for (int i = 0; i < 6; i++) {
        float k = i / 5.0;
        float s = time * (0.10 + 0.10 * k) * (i % 2 ? 1 : -1);
        float x = p.x * (5.5 - 2.6 * k) + i * 2.7;
        float y = 0.56 + 0.075 * i + (0.008 + 0.018 * k) * (sin(x + s) + 0.5 * sin(x * 2.1 - s * 1.6));
        float3 w = lerp(float3(0.74, 0.32, 0.38), float3(0.055, 0.045, 0.16), pow(k, 0.7));
        float glint = exp(-abs(p.x - mid) * (7 - 3 * k)) * exp(-(p.y - y) * 26);
        c = lerp(c, w + float3(1.0, 0.55, 0.30) * glint * 0.5 * (1 - 0.6 * k), smoothstep(-aa, aa, p.y - y));
    }
    // the sun's path winds over the waves as an S
    [branch] if (pad > 0 && p.y > 0.57) {
        float along, v = saturate((p.y - 0.58) / 0.38);
        float2 q = (p - float2(mid, 0.775)) / float2(2.3, 1);
        q.x += 0.012 * sin(p.y * 34 - time * 0.7) + 0.006 * sin(p.y * 90 + time);
        float d = s_line(q, 0.088, along) / (0.016 + 0.010 * v);
        float broken = smoothstep(0.30, 0.75, noise(float2(p.x * 7 + time * 0.10, p.y * 85 - time * 0.35)));
        c += float3(1.0, 0.52, 0.28) * exp(-d * d) * (0.07 + 0.30 * broken) * smoothstep(0, 0.10, along) * smoothstep(1, 0.88, along);
    }
    return finish(c, pos.xy);
}

// ---- shared pieces ----

float ellipse(float2 p, float2 c, float r, float soft) { return smoothstep(r + soft, r - soft, length(p - c)); }

float segment(float2 p, float2 a, float2 b) {
    float2 d = b - a;
    return length(p - a - d * saturate(dot(p - a, d) / dot(d, d)));
}

// A row of pine silhouettes standing on y = base. Returns coverage.
float pines(float2 p, float base, float density, float height, float seed) {
    float x = p.x * density, m = smoothstep(-0.002, 0.002, p.y - base);
    float aa = density * 1.5 / res.y;
    [branch] if (p.y > base - height * 1.05 && p.y < base + 0.01) {
        [unroll] for (int i = -1; i <= 1; i++) {
            float id = floor(x) + i;
            float r = hash(float2(id, seed));
            float h = height * (0.45 + 0.55 * r);
            float v = (p.y - base + h) / h;                        // 0 at the tip, 1 at the foot
            float tier = frac(v * 6 + r);
            float w = v * (0.55 + 0.45 * tier) * 0.36 * h * density;
            float dx = abs(x - id - 0.5 - (hash(float2(id, seed + 5)) - 0.5) * 0.7);
            m = max(m, smoothstep(aa, -aa, dx - w) * step(0, v));
        }
    }
    return m;
}

// ---- rainy window ----

float3 city_lights(float2 p) {
    float3 c = lerp(float3(0.030, 0.050, 0.125), float3(0.20, 0.115, 0.17), smoothstep(0.1, 0.9, p.y));
    [unroll] for (int k = 0; k < 3; k++) {
        float s = 4.2 + k * 2.3;
        float2 g = p * s + k * 13.7, id = floor(g);
        float r = hash(id), r2 = hash(id + 41);
        float rad = 0.20 + 0.13 * r2;
        float2 o = 0.5 + (float2(r2, hash(id + 87)) - 0.5) * (1 - 2 * rad) * 0.9;
        float d = length(frac(g) - o);
        float disc = smoothstep(rad, rad * 0.78, d) * (0.65 + 0.5 * smoothstep(rad * 0.4, rad, d));
        float3 col = r < 0.45 ? float3(1.0, 0.56, 0.20) : r < 0.65 ? float3(1.0, 0.22, 0.18)
                   : r < 0.85 ? float3(0.22, 0.62, 1.0) : float3(0.90, 0.35, 0.85);
        float band = smoothstep(0.18, 0.55, p.y) * smoothstep(1.05, 0.75, p.y);
        c += col * disc * band * step(0.38, hash(id + 19)) * (0.60 + 0.10 * sin(time * 0.5 + r * 60)) * (1 - 0.2 * k);
    }
    // the lamps of a road that winds away as an S
    [branch] if (pad > 0) {
        c *= 0.72;
        float2 q = p - float2(0.60 * res.x / res.y, 0.52);
        [unroll] for (int s = 0; s < 17; s++) {
            float r = hash(float2(s, 91)), size = 0.021 + 0.010 * r;
            float d = length(q - s_point((s + 0.5) / 17, 0.170) * float2(1.25, 1) - (float2(r, hash(float2(s, 17))) - 0.5) * 0.016);
            float disc = smoothstep(size, size - 0.004, d) * (0.62 + 0.38 * smoothstep(size * 0.6, size, d));
            c += lerp(float3(1.0, 0.56, 0.20), float3(1.0, 0.76, 0.42), r) * disc * (0.50 + 0.08 * sin(time * (0.4 + r) + s));
        }
    }
    return c;
}

// xy: how far the water bends the light; z: how much of the pixel is water.
float3 running_drops(float2 p, float2 cells, float radius, float seed) {
    float2 g = p * cells;
    g.y += hash(float2(floor(g.x), seed)) * 17 - time * 0.16;
    float2 id = floor(g), f = frac(g) - 0.5;
    float r = hash(id + seed);
    if (r < 0.35) return 0;
    float a = time * 0.45 + r * 40;
    float y = 0.22 * sin(a + 0.6 * sin(a));                       // slides, then nearly stops
    float x = (hash(id + seed + 9) - 0.5) * 0.5 + 0.05 * sin(p.y * 24 + r * 9);
    float2 d = (f - float2(x, y)) / cells;
    float2 e = d * float2(1, d.y < 0 ? 0.65 : 1);
    float m = smoothstep(radius, radius * 0.75, length(e));
    float2 n = e / radius * m;
    float above = smoothstep(0, -0.05, f.y - y) * smoothstep(-0.5, -0.1, f.y);
    float2 b = float2(d.x, (frac(p.y * 42) - 0.5) / 42);
    float br = radius * 0.36 * above;
    float bm = smoothstep(br, br * 0.6, length(b)) * step(0.001, br);
    n += b / (radius * 0.36) * bm * (1 - m);
    return float3(n, max(max(m, bm), 0.35 * above * smoothstep(radius * 0.7, 0, abs(d.x))));
}

float4 rain(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy / res.y;
    float3 w = running_drops(p, float2(7, 1.7), 0.0215, 3) + running_drops(p + 0.37, float2(12, 2.7), 0.0130, 21);
    float2 g = p * 25, id = floor(g);
    float r = hash(id + 5);
    float life = frac(time * 0.05 + r * 7);
    float2 d = frac(g) - 0.5 - (float2(hash(id + 2), hash(id + 8)) - 0.5) * 0.6;
    float sr = (0.07 + 0.13 * r) * smoothstep(0, 0.1, life) * smoothstep(1, 0.6, life) * step(0.45, hash(id + 31));
    float sm = smoothstep(sr, sr * 0.6, length(d)) * step(0.001, sr);
    w += float3(d / 0.2 * sm, sm) * (1 - saturate(w.z));
    float m = saturate(w.z);
    float3 c = city_lights(p - w.xy * 0.20);
    c = lerp(c * 0.80 + float3(0.012, 0.016, 0.026), c * 1.55 + 0.03, m);
    c += float3(0.50, 0.60, 0.75) * pow(saturate(dot(w.xy, float2(-0.6, -0.75))), 4) * 0.45;
    float2 v = p / float2(res.x / res.y, 1) - 0.5;
    return finish(c * (1.1 - dot(v, v) * 1.1), pos.xy);
}

// ---- galaxy ----

float4 galaxy(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy / res.y;
    float2 q = p - float2(0.5 * res.x / res.y, 0.5);
    float3 c = float3(0.006, 0.007, 0.020) + stars(p) * 0.9 + stars(p * 1.9 + 4) * 0.4;
    float neb = fbm(p * 1.8 + 3);
    c += lerp(float3(0.02, 0.03, 0.09), float3(0.10, 0.02, 0.09), noise(p * 1.3)) * neb * neb * 1.3;
    float2 flat_ = q;
    q = mul(q, float2x2(0.90, 0.43, -0.43, 0.90));                // tilt on screen
    q *= 0.80;
    q.y *= 2.1;                                                    // and away from the viewer
    float rr = length(q) + 1e-4;
    float turn = -log(rr) * 2.6 - time * 0.022;
    float2 sc; sincos(turn, sc.x, sc.y);
    float2 s = float2(q.x * sc.y - q.y * sc.x, q.x * sc.x + q.y * sc.y);  // unwound, so noise follows the arms
    float ang = atan2(s.y, s.x);
    float arms = pow(0.5 + 0.5 * cos(ang * 2), 2.2);
    float dust = fbm(s / rr * 2.2 + float2(rr * 9, 4));
    float fine = fbm(s * 13 + 9);
    float disc = exp(-rr * 4.4) * smoothstep(0.95, 0.35, rr);
    // two arms that open into an S instead of winding up; the dust still streams through them
    if (pad > 0) {
        float along, bend = 0.03 * sin(time * 0.05);
        float2 v = float2(flat_.x + bend * flat_.y, flat_.y) / float2(1.75, 1);
        float d = s_line(v, 0.185, along) / (0.030 + 0.030 * smoothstep(0, 0.5, 0.5 - abs(along - 0.5)));
        arms = lerp(exp(-d * d * (0.7 + 0.6 * dust)) * smoothstep(0, 0.12, 0.5 - abs(along - 0.5)), arms, 0.10);
        disc = exp(-length(v) * 3.4) * smoothstep(0.62, 0.34, length(v));
    }
    float light = disc * (0.18 + 1.6 * arms * (0.35 + dust)) * (0.45 + fine);
    float3 tint = lerp(float3(1.0, 0.74, 0.50), float3(0.36, 0.52, 1.0), smoothstep(0.04, 0.36, rr));
    tint = lerp(tint, float3(1.0, 0.32, 0.62), smoothstep(0.55, 0.78, fine) * arms * smoothstep(0.08, 0.25, rr) * 0.8);
    c = c * (1 - 0.6 * saturate(light)) + tint * light * 1.9;
    c *= 1 - 0.45 * smoothstep(0.48, 0.70, dust) * (1 - arms) * smoothstep(0.55, 0.12, rr);
    float2 g = s * 85, id = floor(g);
    float r = hash(id + 77);
    c += step(0.86, r) * smoothstep(0.30, 0.0, length(frac(g) - 0.5)) * disc * arms * 1.8
       * (0.7 + 0.3 * sin(time * 0.8 + r * 300)) * float3(0.85, 0.92, 1);
    c += float3(1.0, 0.82, 0.60) * (exp(-rr * 17) * 1.1 + exp(-rr * 60) * 0.8);
    return finish(1 - exp(-c * 1.25), pos.xy);
}

// ---- moonlit sea ----

float4 moonsea(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy / res.y;
    float asp = res.x / res.y, hor = 0.60;
    float2 moon = float2(asp * 0.62, 0.27);
    float3 haze = float3(0.13, 0.22, 0.36), c;
    [branch] if (p.y < hor) {
        c = lerp(float3(0.010, 0.018, 0.060), haze, pow(p.y / hor, 1.8));
        float d = length(p - moon), disc = smoothstep(0.077, 0.074, d);
        c += stars(p) * (1 - disc) * smoothstep(0.55, 0.2, p.y) * smoothstep(0.08, 0.35, d);
        c += float3(0.45, 0.58, 0.80) * (exp(-d * 6) * 0.42 + exp(-d * 22) * 0.30);
        float maria = fbm((p - moon) * 22 + 6);
        c = lerp(c, float3(0.98, 0.96, 0.88) * (0.72 + 0.36 * maria), disc);
        float2 k = float2(p.x * 1.7 - time * 0.010, p.y * 5.5);
        float cl = fbm(k + fbm(k * 1.7 + time * 0.008) * 0.9);
        float cover = smoothstep(0.50, 0.80, cl) * smoothstep(0.02, 0.22, p.y);
        float3 lit = float3(0.05, 0.08, 0.16) + float3(0.62, 0.70, 0.85) * exp(-d * 4.2) * (1.15 - cl);
        c = lerp(c, lit, cover * 0.88);
    } else {
        float y = p.y - hor, z = 0.12 / (y + 0.012);
        float2 u = float2((p.x - moon.x) * z * 5, z * 7);
        float fade = saturate(y * 9);
        float n1 = noise(u * float2(1.0, 2.2) + float2(time * 0.25, time * 0.55));
        float n2 = noise(u * float2(2.7, 5.1) + float2(-time * 0.35, time * 0.85) + 7);
        float n3 = noise(u * float2(6.5, 12) + float2(time * 0.5, time * 1.2) + 19);
        float wave = n1 * 0.5 + n2 * 0.32 + n3 * 0.18;
        c = lerp(haze * 0.75, float3(0.008, 0.022, 0.055), pow(saturate(y / 0.4), 0.5));
        c *= 0.55 + 0.9 * lerp(0.5, wave, fade);
        float width = 0.035 + y * 0.42;
        float dx = (p.x - moon.x) / width;
        float path = exp(-dx * dx);
        float glint = smoothstep(0.60 - 0.18 * path, 0.80 - 0.10 * path, lerp(0.62, wave, saturate(y * 25)));
        c += float3(0.88, 0.90, 0.86) * path * glint * (1.05 - y * 1.1);
        c += float3(0.30, 0.42, 0.60) * path * 0.16;
        // the name lies on the water: only waves that catch the moon show it
        float2 lie = float2(p.x + (wave - 0.5) * 0.020, p.y + (n2 - 0.5) * 0.010);
        float d = name_at(float2((lie.x - asp * 0.5) / (0.55 + y * 2.0), (lie.y - 0.80) * 1.35), 0, 0.115, 1.2);
        float on = smoothstep(0.006, -0.006, d), near_ = 0.45 + 0.55 * exp(-abs(p.x - moon.x) * 1.6);
        c += float3(0.60, 0.70, 0.84) * on * near_ * (0.015 + 0.30 * smoothstep(0.52, 0.72, wave));
    }
    // a small sailing boat, drifting very slowly
    float bob = sin(time * 0.7) * 0.0015;
    float2 b = (p - float2(asp * 0.30 + 0.03 * sin(time * 0.01), hor + 0.012 + bob)) / 0.055;
    b.x += b.y * 0.03 * sin(time * 0.5);
    float hull = step(abs(b.y - 0.0) , 0.10) * step(abs(b.x), 0.50 - (b.y + 0.1) * 0.9);
    float sail = step(b.y, -0.16) * step(-1.35, b.y) * step(0.03, b.x) * step(b.x, (b.y + 1.35) * 0.38);
    float jib = step(b.y, -0.16) * step(-1.15, b.y) * step(b.x, -0.03) * step(-(b.y + 1.15) * 0.34, b.x);
    c = lerp(c, float3(0.012, 0.020, 0.040), saturate(hull + sail + jib));
    return finish(c, pos.xy);
}

// ---- snowfall ----

// A heart with a signature under it, drawn on flat snow. Negative inside.
float keepsake(float2 p) {
    float2 h = float2(abs(p.x), 0.052 - p.y) / 0.088;               // the heart stands on its tip
    float d = h.x + h.y > 1 ? length(h - float2(0.25, 0.75)) - 0.35355
        : min(length(h - float2(0, 1)), length(h - 0.5 * max(h.x + h.y, 0))) * sign(h.x - h.y);
    d = abs(d * 0.088 + 0.004) - 0.0052;                           // drawn with a finger, not dug out
    return min(d, text_at(signature, p, float2(0, 0.094), 0.026, 0.34));
}
float4 snowfall(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy / res.y;
    float asp = res.x / res.y, aa = 1.5 / res.y;
    float3 c = lerp(float3(0.10, 0.13, 0.30), float3(0.62, 0.50, 0.66), smoothstep(0.0, 0.62, p.y));
    c = lerp(c, float3(0.98, 0.72, 0.66), smoothstep(0.38, 0.66, p.y) * 0.75);
    c += stars(p) * smoothstep(0.3, 0.0, p.y) * 0.7;
    float m1 = 0.60 - 0.30 * pow(fbm(float2(p.x * 2.1 + 11, 2)), 1.3) - 0.05 * noise(float2(p.x * 11, 5));
    float snowline = fbm(p * float2(16, 9) + 3);
    float3 rock = lerp(float3(0.40, 0.38, 0.56), float3(0.86, 0.80, 0.92), smoothstep(0.40, 0.56, snowline + (0.52 - p.y) * 0.9));
    c = lerp(c, lerp(rock, float3(0.80, 0.62, 0.72), smoothstep(m1, 0.62, p.y) * 0.8), smoothstep(-aa, aa, p.y - m1));
    float2 u = p;
    c = lerp(c, float3(0.47, 0.42, 0.60), pines(u, 0.635 + 0.012 * sin(p.x * 5), 34, 0.075, 1));
    c = lerp(c, float3(0.27, 0.27, 0.45), pines(u, 0.695 + 0.016 * sin(p.x * 4 + 2), 19, 0.135, 2));
    float hill = 0.745 + 0.028 * sin(p.x * 2.6 + 0.6) + 0.006 * sin(p.x * 9);
    float3 snow = lerp(float3(0.80, 0.77, 0.92), float3(0.40, 0.42, 0.66), smoothstep(hill, 1.0, p.y));
    snow += (noise(p * float2(7, 34)) - 0.5) * 0.045;
    // cabin
    float2 cab = float2(asp * 0.66, 0.775);
    float2 q = (p - cab) / 0.10;
    snow += float3(1.0, 0.55, 0.20) * exp(-length((q - float2(0, 0.25)) * float2(0.8, 2.6)) * 1.5) * 0.55;
    // somebody has drawn in the snow: shaded on the side away from the cabin, bright on the other
    float w_, tall_;
    signature.GetDimensions(w_, tall_);
    [branch] if (w_ > 0 && p.y > hill) {
        float2 at = float2(asp * 0.41, 0.838), flat_ = float2(p.x - at.x - (p.y - at.y) * 0.20, (p.y - at.y) * 1.30);
        flat_ += (float2(noise(p * 60), noise(p * 60 + 7)) - 0.5) * 0.0022;
        float2 to_lamp = normalize(cab - p) * 0.0022;
        float dent = keepsake(flat_), relief = keepsake(flat_ + to_lamp) - keepsake(flat_ - to_lamp);
        float edge = exp(-abs(dent) * 420);
        snow = lerp(snow, snow * float3(0.80, 0.82, 0.91), smoothstep(0.0018, -0.0018, dent));
        snow += float3(1.0, 0.76, 0.60) * saturate(relief * 230) * edge * 0.16 - float3(0.26, 0.22, 0.14) * saturate(-relief * 230) * edge * 0.55;
    }
    c = lerp(c, snow, smoothstep(-aa, aa, p.y - hill));
    float wall = step(abs(q.x), 0.70) * step(-0.62, q.y) * step(q.y, 0.12);
    c = lerp(c, float3(0.15, 0.10, 0.14) * (0.85 + 0.3 * step(0.5, frac(q.y * 8))), wall);
    float chimney = step(abs(q.x - 0.42), 0.09) * step(-1.32, q.y) * step(q.y, -0.7);
    c = lerp(c, float3(0.17, 0.12, 0.17), chimney);
    float roof = step(-1.24, q.y) * step(q.y, -0.56) * step(abs(q.x), (q.y + 1.24) * 1.36 + 0.02);
    float gable = step(-1.05, q.y) * step(q.y, -0.56) * step(abs(q.x), (q.y + 1.05) * 1.36);
    c = lerp(c, float3(0.90, 0.88, 0.98), roof);
    c = lerp(c, float3(0.15, 0.10, 0.14), gable);
    float2 wq = abs(float2(abs(q.x) - 0.36, q.y + 0.27));
    float win = step(wq.x, 0.14) * step(wq.y, 0.14), bar = step(0.014, wq.x) * step(0.014, wq.y);
    float flick = 0.93 + 0.07 * noise(float2(time * 3, 1));
    c = lerp(c, float3(1.0, 0.72, 0.30) * flick, win * bar);
    c += float3(1.0, 0.50, 0.18) * exp(-length(float2(abs(q.x) - 0.36, q.y + 0.27)) * 3.4) * 0.40 * flick;
    // smoke
    float up = -1.32 - q.y;
    float sx = q.x - 0.42 - 0.22 * up * 0.6 - 0.10 * sin(up * 2.2 - time * 0.6) * saturate(up);
    float smoke = step(0, up) * smoothstep(0.08 + 0.22 * up, 0, abs(sx)) * exp(-up * 0.8) * (0.4 + noise(float2(q.x * 5, q.y * 4 + time * 0.9)));
    c = lerp(c, float3(0.86, 0.78, 0.86), saturate(smoke) * 0.6);
    // tall trees framing both sides
    float edge = 0.98 - 0.17 * pow(abs(p.x / asp - 0.47) * 2, 2);
    c = lerp(c, float3(0.085, 0.095, 0.20), pines(p, edge, 6.5, 0.46 * smoothstep(0.42, 0.85, abs(p.x / asp - 0.47) * 2) + 0.001, 7));
    // falling snow, far to near
    [unroll] for (int k = 0; k < 6; k++) {
        float s = 30 - k * 4.4;
        float2 g = float2(p.x + 0.02 * sin(time * 0.35 + p.y * 4 + k) + time * 0.006 * k, p.y - time * (0.022 + 0.010 * k)) * s + k * 7.7;
        float2 id = floor(g);
        float r = hash(id + k * 31);
        float2 o = 0.5 + (float2(hash(id + 3), hash(id + 6)) - 0.5) * 0.6;
        float rad = 0.05 + 0.09 * r;
        c = lerp(c, float3(1, 0.98, 1), smoothstep(rad, rad * 0.35, length(frac(g) - o)) * step(0.58, r) * (0.45 + 0.07 * k));
    }
    return finish(c, pos.xy);
}

// ---- fireflies ----

float trunks(float2 p, float density, float width, float seed) {
    float x = p.x * density, id = floor(x), r = hash(float2(id, seed));
    float lean = (hash(float2(id, seed + 3)) - 0.5) * 0.18;
    float dx = abs(frac(x) - 0.5 - (r - 0.5) * 0.5 - lean * (p.y - 0.5));
    float w = width * (0.5 + 0.7 * r) * (0.85 + 0.5 * p.y * p.y) + 0.012 * noise(float2(id, p.y * 14));
    return smoothstep(density * 1.5 / res.y, -density * 1.5 / res.y, dx - w) * step(0.22, hash(float2(id, seed + 8)));
}

float4 fireflies(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy / res.y;
    float asp = res.x / res.y;
    float2 l = (p - float2(asp * 0.52, 0.40)) * float2(0.85, 1.1);
    float glow = exp(-dot(l, l) * 4.5);
    float3 c = lerp(float3(0.020, 0.085, 0.105), float3(0.50, 0.78, 0.60), glow);
    float mist = fbm(float2(p.x * 1.8 - time * 0.02, p.y * 3.2 + time * 0.006));
    float ray = noise(float2((p.x - asp * 0.60) / (p.y + 0.30) * 8 + 3, time * 0.06));
    float3 beams = float3(0.42, 0.55, 0.36) * smoothstep(0.45, 0.95, ray) * glow * smoothstep(0.90, 0.15, p.y);
    [unroll] for (int i = 0; i < 4; i++) {
        float k = i / 3.0;
        float3 tree = lerp(float3(0.13, 0.31, 0.28), float3(0.008, 0.026, 0.030), pow(k, 0.55)) * (0.55 + 0.75 * glow * (1 - k * 0.8));
        float f = 5 + 2 * i;
        float leaves = 0.03 + 0.03 * i + 0.11 * noise(float2(p.x * (6 - i), i * 9.0))
                     + 0.075 * noise(p * f * 4 + i * 5 + 0.15 * sin(time * 0.4 + i)) + 0.045 * noise(p * f * 11 + i);
        float canopy = smoothstep(-0.004, 0.010, leaves - p.y);
        c = lerp(c, tree, max(trunks(p, 15 - i * 3.6, 0.075 + 0.010 * i, i * 11 + 2), canopy));
        c += (float3(0.12, 0.23, 0.19) * mist * smoothstep(0.30, 0.90, p.y) + beams * 0.45) * (1 - k * 0.85);
    }
    // fireflies resting in the shape of the name, between the trees and the grass
    float2 at = float2(asp * 0.5, 0.715);
    float air = name_at(p, at, 0.105, 1.3);
    c += float3(0.55, 0.80, 0.30) * ink_(air) * 0.045;
    float2 fg = p * 95, fi = floor(fg);
    float fr = hash(fi + 41);
    float2 fo = 0.5 + 0.24 * float2(sin(time * (0.5 + fr) + fr * 50), cos(time * (0.4 + fr) + fr * 90));
    float lamp = length(frac(fg) - fo), rest = ink_(name_at((fi + 0.5) / 95, at, 0.105, 1.3) + 0.002);
    c += (float3(1.0, 0.97, 0.55) * smoothstep(0.30, 0.10, lamp) + float3(0.62, 0.74, 0.16) * pow(saturate(1 - lamp * 1.9), 2) * 0.7) * rest * step(0.60, fr) * (0.06 + 0.44 * pow(0.5 + 0.5 * sin(time * (0.7 + fr) + fr * 60), 2));
    float ground = 0.87 + 0.020 * sin(p.x * 3.1) + 0.015 * noise(float2(p.x * 6, 2));
    c = lerp(c, float3(0.012, 0.050, 0.038) * (1 + 2 * glow), smoothstep(-0.03, 0.03, p.y - ground));
    [branch] if (p.y > 0.78) {                                     // grass
        [unroll] for (int j = 0; j < 3; j++) {
            float gx = p.x * (62 - j * 14) + j * 0.37, id = floor(gx), r = hash(float2(id, j + 50));
            float top = 0.89 + 0.040 * j - 0.085 * r, v = saturate((p.y - top) / 0.12);
            float bend = (r - 0.5) * 0.7 + 0.16 * sin(time * 0.7 + id * 0.35);
            float dx = abs(frac(gx) - 0.5 - bend * (1 - v) * (1 - v) * 0.6);
            c = lerp(c, lerp(float3(0.030, 0.105, 0.065) * (1 + glow), float3(0.004, 0.018, 0.015), j * 0.5),
                     smoothstep(0.04, -0.04, dx - v * 0.36) * step(top, p.y));
        }
    }
    // Each firefly wanders inside its own grid cell, so only one per layer is evaluated per pixel.
    [unroll] for (int n = 0; n < 4; n++) {
        float s = 3.4 + n * 1.5;
        float2 g = p * s + n * 3.7, id = floor(g);
        float a = hash(id + n * 9), b = hash(id + n * 9 + 4), e = hash(id + n * 9 + 8);
        float2 o = 0.5 + 0.20 * float2(sin(time * (0.16 + 0.12 * b) + a * 40), sin(time * (0.20 + 0.12 * a) + e * 40))
                 + 0.035 * float2(sin(time * 0.7 + e * 20), cos(time * 0.6 + b * 20));
        float d = length(frac(g) - o);
        float pulse = 0.12 + 0.88 * pow(0.5 + 0.5 * sin(time * (0.5 + 0.6 * e) + b * 50), 2);
        float halo = pow(saturate(1 - d / 0.25), 3);
        pulse *= step(0.42, frac(a * 7.3)) * smoothstep(0.30, 0.55, p.y);
        c += (float3(1.0, 0.97, 0.55) * smoothstep(0.022, 0.008, d) + float3(0.80, 0.85, 0.18) * halo * 0.55) * pulse;
    }
    return finish(c, pos.xy);
}

// ---- neon drive ----

float4 neon(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy / res.y;
    float mid = 0.5 * res.x / res.y, hor = 0.62, aa = 1.5 / res.y;
    float3 c;
    [branch] if (p.y < hor) {
        float h = p.y / hor;
        c = lerp(float3(0.020, 0.010, 0.075), float3(0.34, 0.05, 0.36), pow(h, 2.2));
        c += float3(0.95, 0.25, 0.45) * pow(h, 9) * 0.6 + stars(p) * (1 - h);
        float2 s = p - float2(mid, 0.40);
        float d = length(s), v = (s.y + 0.21) / 0.42;
        float cut = frac(v * 9 - time * 0.10);
        float bars = v < 0.42 ? 1 : smoothstep(0, 0.05, cut - (v - 0.42) * 0.85);
        float3 sun = lerp(float3(1.0, 0.86, 0.32), float3(1.0, 0.14, 0.56), smoothstep(0.05, 0.85, v));
        c += float3(1.0, 0.22, 0.55) * exp(-max(d - 0.21, 0) * 8) * 0.33;
        c = lerp(c, sun, smoothstep(aa, -aa, d - 0.21) * bars);
        float side = smoothstep(0.10, 0.75, abs(p.x - mid));
        [unroll] for (int i = 0; i < 2; i++) {
            float fx = p.x * (7 - 2 * i) + i * 5.3 + 2, id = floor(fx);
            float peak = lerp(hash(float2(id, i + 4)), hash(float2(id + 1, i + 4)), frac(fx));
            float r = hor - (0.02 + (0.27 - 0.08 * i) * peak * side);
            float in_ = smoothstep(-aa, aa, p.y - r);
            c = lerp(c, lerp(float3(0.10, 0.02, 0.20), float3(0.035, 0.008, 0.10), i), in_);
            float3 edge = i ? float3(0.10, 0.85, 1.0) : float3(0.95, 0.20, 0.85);
            c += edge * (exp(-abs(p.y - r) * 420) * 0.8 + exp(-abs(p.y - r) * 50) * 0.16) * side;
        }
    } else {
        float y = p.y - hor, z = 0.16 / (y + 0.004);
        float2 g = float2((p.x - mid) * z * 6, z * 5 + time * 0.55);
        float2 w = max(float2(z * 6, z * z * 5 / 0.16) * 1.4 / res.y, 0.012);
        float2 l = abs(frac(g + 0.5) - 0.5);
        float2 ln = smoothstep(w * 2.0, w * 0.4, l) * saturate(0.35 / w) + exp(-l * 13) * 0.22;
        float far_ = smoothstep(0.0, 0.10, y);
        c = lerp(float3(0.30, 0.04, 0.32), float3(0.022, 0.006, 0.065), smoothstep(0, 0.16, y));
        c += lerp(float3(1.0, 0.22, 0.75), float3(0.15, 0.75, 1.0), saturate(y * 2.6)) * min(ln.x + ln.y, 1.2) * far_;
        c += float3(1.0, 0.30, 0.50) * exp(-abs(p.x - mid) * 5) * exp(-y * 9) * 0.45;
    }
    // a mountain road on the dark hill winds as an S, with a few cars on it
    [branch] if (pad > 0 && p.y < hor && p.x > mid * 1.4) {
        float along, d = s_line((p - float2(2 * mid * 0.86, 0.583)) / float2(3.4, 1), 0.0135, along);
        float cars = smoothstep(0.93, 1.0, frac(along * 3 - time * 0.05)) + 0.6 * smoothstep(0.95, 1.0, frac(along * 4 + time * 0.04));
        c += float3(0.16, 0.55, 0.85) * smoothstep(0.0022, 0.0004, d) * 0.16 + float3(1.0, 0.55, 0.75) * smoothstep(0.0030, 0.0005, d) * cars * 0.75;
    }
    c += float3(1.0, 0.45, 0.80) * exp(-abs(p.y - hor) * 160) * 0.7;
    return finish(c, pos.xy);
}

// ---- sakura ----

float3 sakura_view(float2 p, float asp) {
    float aa = 1.5 / res.y;
    float3 c = lerp(float3(0.46, 0.62, 0.86), float3(0.99, 0.80, 0.80), smoothstep(0.0, 0.60, p.y));
    c = lerp(c, float3(1.0, 0.92, 0.80), smoothstep(0.42, 0.72, p.y) * 0.7);
    float cl = fbm(float2(p.x * 1.5 - time * 0.006, p.y * 8));
    c = lerp(c, float3(1, 0.96, 0.96), smoothstep(0.50, 0.85, cl) * smoothstep(0.62, 0.35, p.y) * 0.7);
    float x = p.x - asp * 0.46, ax = abs(x);
    float peak = 0.255 + 0.36 * (1 - exp(-max(ax - 0.035, 0) * 2.7)) * 1.02 + 0.006 * noise(float2(p.x * 40, 1)) + 0.004 * sin(p.x * 70);
    float cap = 0.375 + 0.065 * (noise(float2(x * 26, 3)) - 0.5) + 0.05 * (noise(float2(x * 60, 9)) - 0.5);
    float streak = noise(float2(x / (p.y - 0.12) * 26, p.y * 3));
    float3 fuji = lerp(float3(0.40, 0.45, 0.68), float3(0.78, 0.70, 0.82), smoothstep(0.36, 0.64, p.y));
    fuji = lerp(float3(0.97, 0.96, 1.0) - 0.10 * smoothstep(-0.05, 0.10, x) - 0.05 * streak, fuji, smoothstep(-0.012, 0.012, p.y - cap - 0.04 * (streak - 0.5)));
    c = lerp(c, fuji, smoothstep(-aa, aa, p.y - peak));
    float hills = 0.635 - 0.075 * fbm(float2(p.x * 3.2 + 8, 1));
    c = lerp(c, lerp(float3(0.50, 0.50, 0.68), float3(0.82, 0.70, 0.78), smoothstep(0.58, 0.66, p.y)), smoothstep(-aa, aa, p.y - hills));
    float shore = 0.664 - 0.022 * fbm(float2(p.x * 9, 5)) - 0.012 * sqrt(abs(sin(p.x * 95 + 3 * sin(p.x * 23))));
    c = lerp(c, lerp(float3(0.93, 0.60, 0.70), float3(0.62, 0.40, 0.56), smoothstep(0.30, 0.70, fbm(p * float2(70, 80)) + (p.y - 0.655) * 9)), smoothstep(-aa, aa, p.y - shore));
    return c;
}

// Distance to the nearest branch.
float branches(float2 b, float s) {
    float d1 = segment(b, float2(s + 0.05, 0.02), float2(s - 0.30, 0.15)) - 0.011;
    float d2 = segment(b, float2(s - 0.30, 0.15), float2(s - 0.68, 0.13)) - 0.006;
    float d3 = segment(b, float2(s - 0.22, 0.12), float2(s - 0.46, 0.30)) - 0.005;
    float d4 = segment(b, float2(s - 0.05, 0.05), float2(s - 0.16, 0.36)) - 0.006;
    float d5 = segment(b, float2(s - 0.48, 0.14), float2(s - 0.62, 0.23)) - 0.0035;
    return min(min(min(d1, d2), min(d3, d4)), d5);
}

// Five-petalled flowers scattered on a grid. rgb: colour, a: coverage.
float4 blossoms(float2 p, float scale, float asp, float seed) {
    float2 g = p * scale + seed, id = floor(g);
    float r = hash(id + seed);
    float2 d = frac(g) - 0.5 - (float2(hash(id + 4), hash(id + 9)) - 0.5) * 0.25;
    // Judged once per flower, at its cell's centre, so no flower is cut in half.
    float2 mid = (id + 0.5 - seed) / scale;
    float cover = 0.95 * smoothstep(0.085, 0.0, branches(mid, asp) + 0.075 * (fbm(mid * 11) - 0.45));
    float a = atan2(d.y, d.x) + r * 6.28, l = length(d);
    float petal = 0.24 + 0.15 * sqrt(abs(cos(a * 2.5)));
    float m = smoothstep(0.03, -0.03, l - petal) * step(r, cover);
    float3 col = lerp(float3(0.90, 0.40, 0.56), float3(1.0, 0.84, 0.90), smoothstep(0.02, 0.26, l)) * (0.86 + 0.2 * hash(id + 13));
    col = lerp(col, float3(1.0, 0.86, 0.45), smoothstep(0.07, 0.04, l));
    return float4(col, m);
}

float4 sakura(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy / res.y;
    float asp = res.x / res.y, water = 0.675;
    float2 q = p;
    if (p.y > water) {
        float d = p.y - water;
        q.y = water - d * 1.35;
        q.x += (noise(float2(p.x * 5, d * 90 - time * 0.35)) - 0.5) * (0.006 + d * 0.10);
    }
    float3 c = sakura_view(q, asp);
    // a row of clipped blossom trees on the far shore; q makes the lake repeat them
    float2 at = float2(asp * 0.5, 0.636);
    float d = name_at(q, at, 0.042, 0.9) + 0.007 * (noise(q * 150) - 0.45);
    c = lerp(c, lerp(float3(0.95, 0.68, 0.77), float3(0.74, 0.46, 0.63), saturate(noise(q * 110) * 0.7 + (q.y - 0.632) * 14)), ink_(d) * 0.85);
    if (p.y > water) {
        c = lerp(c * float3(0.80, 0.86, 0.95), float3(0.50, 0.62, 0.82), 0.12 + 0.6 * (p.y - water));
        c += smoothstep(0.72, 0.95, noise(float2(p.x * 8, (p.y - water) * 130 - time * 0.5))) * 0.10;
    }
    // a branch reaching in from the top right, swaying slightly
    float2 b = p + float2(0.004 * sin(time * 0.5 + p.x * 3), 0.006 * sin(time * 0.4 + p.x * 2));
    float wood = branches(b, asp) + 0.004 * noise(b * 60);
    c = lerp(c, float3(0.24, 0.14, 0.17), smoothstep(0.0025, -0.001, wood));
    [branch] if (wood < 0.16) {
        [unroll] for (int i = 0; i < 3; i++) {
            float4 f = blossoms(b + i * 0.013, 25 - i * 3, asp, i * 17.3 + 2);
            c = lerp(c, f.rgb * (0.80 + 0.10 * i), f.a);
        }
    }
    // drifting petals
    [unroll] for (int k = 0; k < 4; k++) {
        float sc = 11 - k * 2.2;
        float2 g = float2(p.x + time * (0.018 + 0.007 * k) + 0.03 * sin(p.y * 5 + time * 0.4 + k), p.y - time * (0.026 + 0.010 * k)) * sc + k * 5.1;
        float2 id = floor(g);
        float r = hash(id + k * 23);
        float2 d = frac(g) - 0.5 - (float2(hash(id + 3), hash(id + 6)) - 0.5) * 0.6;
        float2 t; sincos(time * (0.5 + r) + r * 40, t.x, t.y);
        d = float2(d.x * t.y - d.y * t.x, d.x * t.x + d.y * t.y);
        d.y *= 1.7 + 0.9 * sin(time * (0.9 + r) + r * 20);
        float m = smoothstep(0.105, 0.075, length(d)) * step(0.66, r);
        c = lerp(c, lerp(float3(0.96, 0.60, 0.72), float3(1.0, 0.86, 0.91), saturate(0.5 + d.x * 5)), m * 0.9);
    }
    return finish(c, pos.xy);
}

// ==== scenes with flat, outlined shapes ====

float box(float2 p, float2 c, float2 half_, float r) {
    float2 d = abs(p - c) - half_ + r;
    return length(max(d, 0)) + min(max(d.x, d.y), 0) - r;
}
float px() { return 0.75 / res.y; }
void fill(inout float3 c, float d, float3 col) { c = lerp(c, col, smoothstep(px(), -px(), d)); }

// ---- cosmos: a flat, colourful planet ----

// Rows of long pills, as used for clouds and land on flat planets.
float pills(float2 u, float rows, float len, float cover, float seed) {
    float row = floor(u.y * rows), y = frac(u.y * rows) - 0.5;
    float x = u.x * rows / len + hash(float2(row, seed)) * 19;
    float id = floor(x), r = hash(float2(id, row + seed * 7));
    float w = 0.5 * len * (0.45 + 0.5 * r);
    float d = length(float2(max(abs((frac(x) - 0.5) * len) - w + 0.5, 0), y)) - 0.47;
    return r < cover ? d / rows : 1;
}

float4 cosmos(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy / res.y;
    float asp = res.x / res.y;
    float2 C = float2(asp * 0.60, 0.45), q = p - C;
    const float R = 0.235;
    float d = length(q);
    // stepped glow
    float3 c = float3(0.040, 0.045, 0.175);
    c = lerp(c, float3(0.055, 0.065, 0.250), step(d, 0.62));
    c = lerp(c, float3(0.075, 0.085, 0.330), step(d, 0.47));
    c = lerp(c, float3(0.105, 0.110, 0.430), step(d, 0.35));
    // nebula streaks and stars
    float2 n = float2(p.x + time * 0.004, p.y + p.x * 0.22);
    fill(c, max(pills(n, 26, 9, 0.42, 3), abs(p.y + p.x * 0.22 - 0.42) - 0.11), c + float3(0.12, 0.02, 0.16));
    float2 g = p * 15, id = floor(g);
    float r = hash(id);
    float2 o = frac(g) - 0.5 - (float2(hash(id + 3), hash(id + 5)) - 0.5) * 0.7;
    float tw = 0.75 + 0.25 * sin(time * (0.8 + r) + r * 60);
    float spark = r > 0.90 ? min(abs(o.x), abs(o.y)) * 5 + max(abs(o.x), abs(o.y)) - 0.16 * tw : length(o) - 0.045 * tw;
    if (r > 0.45) fill(c, spark / 15, r > 0.75 ? float3(1.0, 0.86, 0.45) : float3(0.55, 0.70, 1.0));
    // comet
    float ct = frac(time / 19);
    float2 k = p - float2(asp * (1.25 - 1.7 * ct), -0.05 + 0.62 * ct);
    float2 a = float2(dot(k, float2(0.937, -0.350)), dot(k, float2(0.350, 0.937)));
    fill(c, max(abs(a.y) - 0.012 * saturate(1 - a.x / 0.30), max(-a.x, a.x - 0.30)), float3(0.30, 0.42, 0.95));
    fill(c, max(abs(a.y) - 0.007 * saturate(1 - a.x / 0.18), max(-a.x, a.x - 0.18)), float3(0.55, 0.85, 1.0));
    fill(c, length(a) - 0.012, float3(0.95, 0.98, 1.0));
    // the moon and a rocket share the work: behind the planet first, in front of it later
    float mt = time * 0.16;
    float2 mo = C + float2(cos(mt) * 0.40, sin(mt) * 0.085 - cos(mt) * 0.05);
    [unroll] for (int turn = 0; turn < 2; turn++) {
        if ((sin(mt) > 0) == (turn == 1)) {
            float2 m = p - mo;
            float md = length(m) - 0.042;
            fill(c, md - 0.010, float3(0.13, 0.13, 0.48));
            fill(c, md, m.x > 0 ? float3(0.62, 0.60, 0.84) : float3(0.88, 0.86, 0.98));
            fill(c, max(md, min(min(length(m - float2(-0.014, -0.012)) - 0.010, length(m - float2(0.013, 0.012)) - 0.012), length(m - float2(-0.012, 0.020)) - 0.006)),
                 m.x > 0 ? float3(0.50, 0.48, 0.74) : float3(0.72, 0.70, 0.90));
        }
        if (turn == 0 && d < R + 0.02) {
            float2 s = q / R;
            float lon = asin(clamp(s.x / sqrt(max(1 - s.y * s.y, 0.02)), -1, 1));
            float2 u = float2(lon * 0.62 + time * 0.022, s.y);
            float3 body = float3(1.0, 0.36, 0.42);
            fill(body, pills(u, 7.0, 5.5, 0.62, 1) * R, float3(1.0, 0.56, 0.32));
            fill(body, pills(u + 0.31, 8.5, 6.5, 0.36, 5) * R, float3(0.86, 0.18, 0.50));
            float2 e = float2(lon * 0.62 + time * 0.022, s.y) - float2(floor(lon * 0.62 + time * 0.022 + 0.5), 0.34);
            fill(body, (length(e * float2(1, 1.7)) - 0.22) * R, float3(1.0, 0.80, 0.38));
            fill(body, (length(e * float2(1, 1.7)) - 0.13) * R, float3(1.0, 0.93, 0.68));
            fill(body, pills(float2(lon * 0.62 + time * 0.040, s.y) + 0.13, 11, 5, 0.26, 9) * R, float3(1.0, 0.94, 0.90));
            if (s.x > 0.02 + 0.30 * sqrt(max(1 - s.y * s.y, 0))) body = body * float3(0.66, 0.50, 0.78);
            fill(c, d - R - 0.012, float3(0.050, 0.050, 0.240));
            fill(c, d - R, body);
        }
    }
    // ringed neighbour
    float2 v = p - float2(asp * 0.14, 0.62);
    float2 t = float2(v.x * 0.94 - v.y * 0.34, v.x * 0.34 + v.y * 0.94);
    float ring = abs(length(t * float2(1, 3.6)) - 0.112) - 0.013, vd = length(v) - 0.066;
    if (t.y < 0) fill(c, ring, float3(0.98, 0.78, 0.40));
    float3 teal = v.x * 0.8 + v.y * 0.5 > 0.012 ? float3(0.05, 0.48, 0.60) : float3(0.14, 0.76, 0.76);
    fill(teal, pills(t / 0.13 + 0.2, 6, 5, 0.42, 2) * 0.13, teal * 1.18 + 0.04);
    fill(c, vd, teal);
    if (t.y >= 0) fill(c, ring, float3(1.0, 0.86, 0.50));
    // rocket on a long arc
    float ra = -2.5 + frac(time / 34) * 6.2;
    float2 rc = float2(asp * 0.42, 0.86) + float2(sin(ra) * 0.95, -cos(ra) * 0.62);
    float2 dir = normalize(float2(cos(ra) * 0.95, sin(ra) * 0.62));
    float2 w = p - rc;
    w = float2(dot(w, dir), dot(w, float2(-dir.y, dir.x)));
    if (abs(w.y) < 0.05 && w.x > -0.22 && w.x < 0.06) {
        float puff = frac(w.x * 34 + time * 1.6) - 0.5, fade = saturate(1 + (w.x + 0.03) / 0.17);
        if (w.x < -0.035) fill(c, length(float2(puff / 34, w.y)) - 0.010 * fade, float3(0.80, 0.84, 1.0));
        fill(c, max(abs(w.y) - 0.012 - (w.x + 0.035) * 0.25, max(w.x + 0.026, -w.x - 0.055 - 0.006 * sin(time * 30))), float3(1.0, 0.70, 0.22));
        fill(c, max(abs(w.y) - 0.021, abs(w.x + 0.020) - 0.011 + abs(w.y) * 0.3), float3(0.95, 0.26, 0.36));
        float hull = max(length(float2(w.x, abs(w.y) + 0.030)) - 0.044, -w.x - 0.028);
        fill(c, hull, w.y > 0 ? float3(0.76, 0.78, 0.92) : float3(0.98, 0.98, 1.0));
        fill(c, max(hull, 0.014 - w.x), float3(0.95, 0.26, 0.36));
        fill(c, length(w - float2(-0.002, 0)) - 0.0068, float3(0.16, 0.42, 0.86));
    }
    // letters standing among the plants, coloured by the planet above them
    float2 at = float2(asp * 0.30, 0.842);
    float nd = name_at(p, at, 0.080, 0.8), back = name_at(p + float2(0.007, -0.004), at, 0.080, 0.8);
    fill(c, back, float3(0.15, 0.08, 0.34));
    fill(c, nd, p.y < 0.842 ? float3(0.76, 0.38, 0.72) : float3(0.60, 0.29, 0.68));
    fill(c, max(nd, 0.0035 - name_at(p + float2(0.0025, -0.003), at, 0.080, 0.8)), float3(1.0, 0.52, 0.56));
    // foreground hills and swaying plants
    [unroll] for (int h = 0; h < 2; h++) {
        float top = 0.905 + 0.045 * h + 0.022 * sin(p.x * (3.4 + h) + h * 2.2 + 0.6);
        float cells = 9.0 - 2.5 * h, gx = p.x * cells + h * 0.4, gi = floor(gx), gr = hash(float2(gi, h + 60));
        float tall = 0.045 + 0.085 * gr, up = top - p.y;
        float sway = sin(time * 0.8 + gi * 1.7) * 0.012 * up / 0.1;
        float2 b = float2((frac(gx) - 0.5) / cells - sway, up - tall);
        float3 pc = gr < 0.33 ? float3(0.98, 0.34, 0.52) : gr < 0.66 ? float3(0.12, 0.74, 0.72) : float3(1.0, 0.72, 0.28);
        float3 stem = float3(0.34, 0.16, 0.56) * (1 + 0.35 * h);
        fill(c, max(abs(b.x) - 0.0042, max(b.y, -up - 0.03)), stem);
        fill(c, box(b, float2(0, -tall * 0.45), float2(0.022, 0.0042), 0.004), stem);
        fill(c, length(b) - 0.017 - 0.010 * gr, b.x > 0.003 ? pc * 0.78 : pc);
        fill(c, length(b - float2(-0.022, -tall * 0.40)) - 0.0095, pc);
        fill(c, length(b - float2(0.022, -tall * 0.40)) - 0.0095, pc * 0.8);
        fill(c, up, h ? float3(0.30, 0.13, 0.50) : float3(0.21, 0.11, 0.42));
        fill(c, max(up + 0.016, pills(p + 0.3 * h, 38, 8, 0.38, h + 4)), h ? float3(0.37, 0.17, 0.57) : float3(0.26, 0.14, 0.48));
    }
    return finish(c, pos.xy);
}

// ---- the great sheep war: a short story, told on a loop ----

void inked(inout float3 c, float d, float3 col) {
    fill(c, d - 0.0030, float3(0.05, 0.05, 0.07));
    fill(c, d, col);
}

float line_(float2 p, float2 a, float2 b, float w) { return segment(p, a, b) - w; }

// One little soldier, about 0.17 tall. q: from the feet, y up. side: 1 looks right.
void soldier(inout float3 c, float2 q, float side, float3 coat, float step_, float anger, float love, bool leader) {
    q.x *= side;
    if (abs(q.x) > 0.095 || q.y < -0.012 || q.y > (leader ? 0.235 : 0.215)) return;
    float s = sin(step_) * 0.014;
    inked(c, line_(q, float2(-0.012, 0.035), float2(-0.013 + s, 0.004), 0.0055), float3(0.24, 0.22, 0.28));
    inked(c, line_(q, float2(0.012, 0.035), float2(0.013 - s, 0.004), 0.0055), float3(0.24, 0.22, 0.28));
    if (!leader) {                                                 // spear
        inked(c, line_(q, float2(0.040, 0.020), float2(0.046, 0.170), 0.0022), float3(0.58, 0.40, 0.25));
        float2 t = q - float2(0.0465, 0.182);
        inked(c, max(abs(t.x) * 1.8 + t.y * 0.7 - 0.012, -t.y - 0.010), float3(0.85, 0.88, 0.92));
    } else {                                                       // cape
        float wave = 0.006 * sin(q.y * 60 + time * 4);
        inked(c, box(q, float2(-0.028 + wave - (0.08 - q.y) * 0.22, 0.056), float2(0.019, 0.036), 0.008), coat * 0.62);
    }
    float body = box(q, float2(0, 0.058), float2(0.024 + (0.09 - q.y) * 0.10, 0.032), 0.011);
    inked(c, body, coat);
    fill(c, max(body, abs(q.y - 0.050) - 0.0045), float3(0.96, 0.82, 0.42));
    float lift = love * 0.040 + (leader ? anger * 0.030 : 0);
    inked(c, line_(q, float2(0.018, 0.076), float2(0.041, 0.060 + lift), 0.0058), coat * 0.9);
    // a plain round head
    float2 h = q - float2(0.004, 0.122);
    inked(c, length(h * float2(1, 1.06)) - 0.036, float3(0.99, 0.97, 0.94));
    float blink = frac(time * 0.27 + side * 0.3 + coat.r) > 0.965 ? 0.15 : 1;
    if (love > 0.5) {
        fill(c, max(abs(length(h - float2(0.004, -0.004)) - 0.0055) - 0.0014, -(h.y + 0.003)), 0.05);
        fill(c, max(abs(length(h - float2(0.023, -0.004)) - 0.0055) - 0.0014, -(h.y + 0.003)), 0.05);
        fill(c, length((h - float2(-0.006, -0.014)) * float2(1, 1.5)) - 0.006, float3(1.0, 0.66, 0.68));
        fill(c, max(length(h - float2(0.014, -0.014)) - 0.007, h.y + 0.014), float3(0.55, 0.12, 0.16));
    } else {
        fill(c, length((h - float2(0.004, 0.001)) * float2(1, 1 / blink)) - 0.0040, 0.05);
        fill(c, length((h - float2(0.023, 0.001)) * float2(1, 1 / blink)) - 0.0040, 0.05);
        if (anger > 0.3) {
            fill(c, line_(h, float2(-0.005, 0.014), float2(0.009, 0.008), 0.0017), 0.05);
            fill(c, line_(h, float2(0.031, 0.013), float2(0.018, 0.008), 0.0017), 0.05);
            fill(c, box(h, float2(0.014, -0.016), float2(0.009, 0.0042 * (0.6 + 0.4 * sin(time * 14))), 0.002), float3(0.45, 0.08, 0.12));
        } else fill(c, line_(h, float2(0.008, -0.015), float2(0.019, -0.015), 0.0014), 0.05);
    }
    // helmet
    float dome = max(length(h * float2(1, 1.06)) - 0.041, 0.011 - h.y + h.x * 0.12);
    inked(c, dome, leader ? float3(0.98, 0.78, 0.30) : float3(0.74, 0.77, 0.83));
    fill(c, max(dome, abs(h.y - 0.015 - h.x * 0.12) - 0.0034), leader ? float3(0.80, 0.52, 0.16) : float3(0.52, 0.55, 0.64));
    if (leader) {
        float2 u = h - float2(-0.004, 0.040);
        inked(c, max(length(u * float2(1, 1.1)) - 0.036, max(0.026 - length(u + float2(0, 0.014)), -u.y - 0.004)), coat);
    }
}

void heart(inout float3 c, float2 q, float s, float3 col) {        // q: y up
    q /= s; q.x = abs(q.x);
    float d = q.x + q.y > 1 ? length(q - float2(0.5, 0.5)) - 0.7071 * 0.98 : max((q.x + abs(q.y) * (q.y < 0 ? 1 : 0) - 1) * 0.7071, -1);
    if (q.y < 0) d = (q.x - q.y - 1) * 0.7071;
    fill(c, d * s, col);
}

void bubble(inout float3 c, float2 q, float side, float show) {
    if (show <= 0.01) return;
    q /= show;
    inked(c, line_(q, float2(-0.030 * side, -0.040), float2(-0.050 * side, -0.064), 0.004), float3(1, 1, 1));
    inked(c, box(q, 0, float2(0.066, 0.040), 0.030), float3(1, 1, 1));
}

float during(float t, float a, float b) { return smoothstep(a, a + 0.5, t) * smoothstep(b, b - 0.5, t); }

float4 sheepwar(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy / res.y;
    float asp = res.x / res.y, mid = asp * 0.5, T = fmod(time, 52);
    // a map-coloured valley under a pale sky
    float3 c = lerp(float3(0.36, 0.66, 0.95), float3(0.80, 0.92, 0.99), smoothstep(0, 0.55, p.y));
    float2 sun = p - float2(asp * 0.84, 0.17);
    float ray = atan2(sun.y, sun.x) + time * 0.05;
    inked(c, length(sun) - 0.075 - 0.005 * sin(ray * 12), float3(1.0, 0.82, 0.30));
    fill(c, length(sun) - 0.060, float3(1.0, 0.92, 0.55));
    [unroll] for (int k = 0; k < 3; k++) {
        float x = frac(k * 0.37 + time * (0.0032 + 0.001 * k)) * (asp + 0.5) - 0.25;
        float2 q = p - float2(x, 0.13 + 0.085 * k);
        float cl = min(min(length(q - float2(-0.045, 0.006)) - 0.028, length(q - float2(0, -0.010)) - 0.041), length(q - float2(0.048, 0.007)) - 0.027);
        cl = min(cl, box(q, float2(0, 0.021), float2(0.074, 0.013), 0.012));
        inked(c, cl, float3(1, 1, 1));
    }
    float far_ = 0.50 - 0.055 * sin(p.x * 2.7 + 0.5) - 0.02 * sin(p.x * 7.1);
    inked(c, far_ - p.y, float3(0.50, 0.76, 0.62));
    // a road winds down from the hilltop in an S, narrow far away and wider as it comes near
    [branch] if (pad > 0 && p.y < 0.62) {
        float v = saturate((p.y - far_) / (0.612 - far_)), turn = 6.2832 * pow(v + 0.001, 0.80), reach = 0.032 + 0.055 * v;
        float slope = (reach * cos(turn) * 6.2832 * 0.80 * pow(v + 0.001, -0.20) + 0.055 * sin(turn)) / (0.612 - far_);
        float d = abs(p.x - asp * 0.262 + reach * sin(turn)) / sqrt(1 + slope * slope), wide = 0.0016 + 0.0105 * v * v + 0.003 * v;
        float on = far_ - p.y + 0.002;
        fill(c, max(d - wide - 0.0014, on), float3(0.43, 0.67, 0.53));
        fill(c, max(d - wide, on), lerp(float3(0.72, 0.80, 0.64), float3(0.86, 0.82, 0.62), v));
    }
    // two rival castles
    [unroll] for (int s0 = 0; s0 < 2; s0++) {
        float side = s0 ? -1 : 1;
        float3 team = s0 ? float3(0.90, 0.27, 0.25) : float3(0.23, 0.47, 0.92);
        float2 q = float2((p.x - (s0 ? asp * 0.915 : asp * 0.085)) * side, 0.60 - p.y);
        float notch = step(0.5, frac(q.x * 38)) * 0.014;
        inked(c, box(q, float2(0, 0.055), float2(0.085, 0.075), 0.002) + (q.y > 0.112 ? notch : 0), float3(0.80, 0.78, 0.76));
        inked(c, box(q, float2(-0.066, 0.085), float2(0.027, 0.115), 0.002) + (q.y > 0.182 ? notch : 0), float3(0.88, 0.86, 0.84));
        inked(c, box(q, float2(0.066, 0.075), float2(0.024, 0.095), 0.002) + (q.y > 0.152 ? notch : 0), float3(0.88, 0.86, 0.84));
        inked(c, box(q, float2(0, 0.02), float2(0.021, 0.048), 0.020), float3(0.34, 0.24, 0.20));
        inked(c, line_(q, float2(-0.066, 0.19), float2(-0.066, 0.275), 0.0018), float3(0.45, 0.32, 0.22));
        float fw = 0.005 * sin(q.x * 70 - time * 5);
        inked(c, box(q, float2(-0.034, 0.255 + fw), float2(0.030, 0.018), 0.002), team);
    }
    float near_ = 0.60 + 0.012 * sin(p.x * 3.3 + 1);
    inked(c, near_ - p.y, float3(0.62, 0.84, 0.42));
    fill(c, max(near_ + 0.018 - p.y, pills(p * float2(1, 1.6), 26, 7, 0.20, 3)), float3(0.56, 0.78, 0.37));
    float2 tg = p * float2(11, 15), ti = floor(tg);
    float2 tf = (frac(tg) - 0.5) / float2(11, 15);
    if (p.y > near_ + 0.05 && hash(ti + 4) > 0.72)
        fill(c, min(line_(tf, float2(0, 0.007), float2(-0.006, -0.004), 0.0014), min(line_(tf, float2(0, 0.007), float2(0, -0.008), 0.0014), line_(tf, float2(0, 0.007), float2(0.006, -0.004), 0.0014))), float3(0.36, 0.62, 0.28));

    // ---- the plot ----
    // 0 march in, 9 glare and shout, 17 a sheep strolls in, 23 everybody melts,
    // 33 the sheep leaves, 39 they remember the war, look at each other, and go home as friends
    float gap = asp * 0.62 * (1 - smoothstep(0, 9, T)) + asp * 0.75 * smoothstep(42, 52, T);
    bool walking = T < 8.6 || T > 42.5;
    float home = T > 42.3 ? -1 : 1;
    float anger = max(during(T, 9, 18.5), 0);
    float love = max(step(22.5, T) * step(T, 34.5), step(38.5, T) * step(T, 42.3));
    float walk = walking ? time * 9 : 0;
    float hopy = love * 0.016 * abs(sin(time * 5));
    [unroll] for (int a = 0; a < 2; a++) {
        float side = a ? -1 : 1;
        float3 team = a ? float3(0.90, 0.27, 0.25) : float3(0.23, 0.47, 0.92);
        float lead = 0.215 + gap;
        [unroll] for (int row = 0; row < 3; row++) {
            float ground_ = 0.735 + 0.082 * row, size = 0.86 + 0.13 * row, spacing = 0.108 * size;
            float x = (mid - p.x) * side - lead - 0.115 - 0.045 * ((row + 1) % 2);   // how far behind the leader
            float n = clamp(floor(x / spacing + 0.5), 0, 3);
            float ph = n * 1.9 + row * 1.1;
            float bob = walking ? abs(sin(walk * 0.5 + ph)) * 0.006 : love * 0.016 * abs(sin(time * 5 + ph)) + anger * 0.004 * abs(sin(time * 12 + ph));
            float2 q = float2(-(x - n * spacing) * side, ground_ - p.y - bob) / size;
            fill(c, (length(float2(q.x, (ground_ + 0.002 - p.y) / size * 3.2)) - 0.034) * size * 0.6, float3(0.47, 0.70, 0.32));
            soldier(c, q, side * home, team, walking ? walk + ph : 0, anger * step(0.4, frac(n * 0.37 + row * 0.6 + 0.3)), love, false);
        }
        float shake = anger * 0.003 * sin(time * 37 + a);
        float lb = walking ? abs(sin(walk * 0.5)) * 0.007 : hopy;
        float2 l = float2((p.x - mid) + side * lead + shake, 0.845 - p.y - lb) / 1.32;
        fill(c, (length(float2(l.x, (0.847 - p.y) / 1.32 * 3.2)) - 0.040) * 0.7, float3(0.47, 0.70, 0.32));
        soldier(c, l, side * home, team, walk, anger, love, true);
        // what the leaders are saying
        float2 b = float2(p.x - mid + side * (lead - 0.055), 0.528 - p.y);
        float shout = a ? during(T, 12.6, 15.6) : during(T, 9.6, 12.6);
        float both = during(T, 15.6, 18.6), coo = during(T, 24, 33), hm = during(T, 36, 39), friends_ = during(T, 39, 42.5);
        float show = max(max(shout, both), max(max(coo, hm), friends_));
        bubble(c, b, side, show);
        if (show > 0.8) {
            if (coo > 0.5 || friends_ > 0.5) heart(c, (b - float2(0, -0.005)) * float2(1, 1), 0.017 + 0.002 * sin(time * 6), float3(0.93, 0.25, 0.36));
            else if (hm > 0.5) {
                [unroll] for (int e = -1; e <= 1; e++) fill(c, length(b - float2(e * 0.024, 0.004 * sin(time * 5 + e))) - 0.0068, 0.2);
            } else {                                              // crossed swords
                float2 m = float2(abs(b.x), b.y);
                fill(c, min(line_(b, float2(-0.020, -0.018), float2(0.020, 0.022), 0.0030), line_(b, float2(0.020, -0.018), float2(-0.020, 0.022), 0.0030)), float3(0.40, 0.44, 0.52));
                fill(c, line_(m, float2(0.008, -0.017), float2(0.021, -0.006), 0.0028), float3(0.80, 0.52, 0.16));
                fill(c, line_(m, float2(0.017, -0.015), float2(0.024, -0.023), 0.0032), float3(0.45, 0.28, 0.16));
            }
        }
    }
    // the sheep
    float in_ = smoothstep(16.5, 22, T), out_ = smoothstep(33.5, 41, T);
    if (T > 16 && T < 42) {
        bool trot = T < 21.6 || T > 33.8;
        float2 q = float2(p.x - mid + (1 - in_) * 0.02 , 0.905 - p.y);
        float depth = (1 - in_) + out_;                            // strolls up from the front edge, and back down
        q.y += depth * 0.30; q.x += (1 - in_) * 0.26 - out_ * 0.26;
        q.y -= trot ? abs(sin(time * 8)) * 0.006 : 0;
        float look_ = T > 33.5 || T < 21.6 ? 1 : (frac(T * 0.17) < 0.5 ? 1 : -1);
        q.x *= look_;
        float lg = trot ? 0.009 * sin(time * 16) : 0;
        [unroll] for (int g = 0; g < 4; g++)
            inked(c, line_(q, float2(-0.032 + g * 0.019, 0.040), float2(-0.032 + g * 0.019 + (g % 2 ? lg : -lg), 0.006), 0.0045), float3(0.22, 0.20, 0.24));
        float wool = length((q - float2(-0.003, 0.066)) * float2(0.82, 1)) - 0.034;
        [unroll] for (int j = 0; j < 9; j++) {
            float2 at = float2(cos(j * 0.698) * 0.044 - 0.003, sin(j * 0.698) * 0.029 + 0.066);
            wool = min(wool, length(q - at) - 0.0165);
        }
        inked(c, wool, float3(1.0, 0.99, 0.96));
        float2 h = q - float2(0.052, 0.086);
        inked(c, line_(h, float2(-0.013, 0.010), float2(-0.026, 0.004), 0.0055), float3(0.30, 0.27, 0.32));
        inked(c, length(h * float2(1, 0.80)) - 0.0185, float3(0.30, 0.27, 0.32));
        inked(c, min(length(h - float2(-0.006, 0.020)) - 0.0105, length(h - float2(0.006, 0.022)) - 0.0095), float3(1.0, 0.99, 0.96));
        fill(c, length(h - float2(0.006, 0.002)) - 0.0050, float3(1, 1, 1));
        fill(c, length(h - float2(0.0075, 0.002)) - 0.0024, 0.03);
    }
    // hearts float up while everyone melts
    float mood = during(T, 23, 34.5);
    if (mood > 0) {
        float2 g = float2(p.x * 8, (p.y + time * 0.055) * 7), id = floor(g);
        float r = hash(id + 2);
        float2 q = (frac(g) - 0.5) / float2(8, 7);
        q.x += 0.012 * sin(time * 1.6 + r * 20);
        if (r > 0.62 && abs(p.x - mid) < 0.62) heart(c, float2(q.x, -q.y), 0.010 * mood * smoothstep(0.30, 0.42, p.y) * smoothstep(0.80, 0.62, p.y) + 1e-4, float3(0.97, 0.42, 0.50));
    }
    return finish(c, pos.xy);
}

// ---- reef ----

float4 reef(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy / res.y;
    float asp = res.x / res.y;
    float3 c = lerp(float3(0.10, 0.56, 0.72), float3(0.010, 0.060, 0.170), smoothstep(-0.05, 0.95, p.y));
    float a = (p.x - asp * 0.35) / (p.y + 0.55);
    float rays = noise(float2(a * 7, time * 0.10)) * noise(float2(a * 17 + 4, time * 0.16));
    c += float3(0.28, 0.52, 0.50) * smoothstep(0.18, 0.62, rays) * smoothstep(0.85, 0.0, p.y) * 0.55;
    float caustic = 1 - abs(2 * noise(float2(p.x * 9 + time * 0.3, p.y * 34 - time * 0.4)) - 1);
    c += float3(0.35, 0.55, 0.50) * pow(caustic, 7) * smoothstep(0.13, 0.0, p.y) * 0.6;
    // a distant shoal
    [unroll] for (int k = 0; k < 2; k++) {
        float size = 0.034 + 0.020 * k;
        float2 q = p - float2(frac(time * (0.010 + 0.004 * k) + 0.45 * k) * (asp + 1.6) - 0.8, 0.36 + 0.22 * k + 0.03 * sin(time * 0.2 + k));
        float2 g = q / float2(size * 1.9, size), id = floor(g);
        float env = length((id + 0.5) * float2(size * 1.9, size) * float2(0.75, 2.1)) - 0.24;   // whole fish only
        float r = hash(id + k * 9);
        float2 f = (frac(g) - 0.5) * float2(1.9, 1) - (float2(r, hash(id + 5)) - 0.5) * float2(0.7, 0.4);
        f.y += 0.05 * sin(time * 5 + r * 20 + f.x * 3);
        float fish = min(length(f * float2(0.52, 1.5)) - 0.17, max(abs(f.y) + f.x * 0.9 + 0.20, -f.x - 0.52));
        if (env < 0 && r > 0.28) c = lerp(c, k ? float3(0.98, 0.70, 0.32) : float3(0.20, 0.52, 0.66), smoothstep(0.03, -0.03, fish) * (0.75 + 0.2 * k));
    }
    // jellyfish
    [unroll] for (int j = 0; j < 4; j++) {
        float s = 0.115 - 0.022 * j, pulse = sin(time * (1.1 + 0.15 * j) + j * 2);
        float2 o = float2(asp * (0.70 - 0.19 * j + 0.32 * (j == 1) + 0.02) + 0.03 * sin(time * 0.13 + j), 0.33 + 0.12 * (j % 2) + 0.045 * sin(time * 0.21 + j * 1.7));
        float2 q = (p - o) / s;
        float dist = length(q);
        float3 tint = j % 2 ? float3(0.55, 0.62, 1.0) : float3(1.0, 0.50, 0.78);
        c += tint * exp(-dist * 1.9) * 0.24;
        if (abs(q.x) < 1.4 && q.y > -1.2 && q.y < 3.6) {
            float wide = 0.86 + 0.09 * pulse;
            float2 b = float2(q.x / wide, q.y / (0.80 - 0.07 * pulse));
            float rim = 0.16 + 0.05 * sin(q.x * 13);
            float bell = max(length(b) - 1, b.y - rim);
            float edge = smoothstep(0.03, -0.03, bell);
            c = lerp(c, tint * (0.62 + 0.5 * saturate(-b.y)) + 0.10, edge * (0.42 + 0.45 * smoothstep(0.55, 1.0, length(b))));
            c += tint * edge * smoothstep(0.5, 0.1, length(b - float2(0, -0.15))) * 0.40;
            [unroll] for (int t = 0; t < 5; t++) {
                float x = (t - 2) * 0.30 * wide, down = saturate((q.y - 0.1) / (2.6 + 0.6 * sin(t * 2.4)));
                float sway = 0.16 * down * sin(q.y * 2.4 - time * 1.6 + t) + 0.10 * down * sin(time * 0.5 + t * 2);
                float w = 0.034 * (1 - down);
                c = lerp(c, tint * 0.95 + 0.08, smoothstep(w + 0.02, w, abs(q.x - x - sway)) * step(0.1, q.y) * (1 - down) * 0.75);
            }
        }
    }
    // a sunken stone name, overgrown, with sunlight rippling over it
    float2 at = float2(asp * 0.5, 0.765), sway_ = p + 0.0015 * float2(sin(p.y * 40 + time), 0);
    float sd = name_at(sway_, at, 0.108, 1.2) + 0.006 * (noise(p * 70) - 0.5);
    float thick = name_at(sway_ + float2(0.009, 0.004), at, 0.108, 1.2) + 0.006 * (noise(p * 70) - 0.5);
    float web = pow(1 - abs(2 * noise(float2(p.x * 24 + time * 0.35, p.y * 30 - time * 0.25)) - 1), 5);
    float upper = saturate((name_at(sway_ - float2(0, 0.006), at, 0.108, 1.2) - sd) * -110);
    fill(c, thick, lerp(c, float3(0.025, 0.150, 0.240), 0.45));
    float3 stone_ = lerp(float3(0.150, 0.470, 0.560), float3(0.065, 0.270, 0.380), smoothstep(0.68, 0.80, p.y)) * (0.80 + 0.40 * noise(p * 46));
    fill(c, sd, lerp(c, stone_ + float3(0.16, 0.36, 0.34) * web * 0.6 + float3(0.10, 0.30, 0.28) * upper, 0.62));
    // reef floor in three depths, with weed, fans and coral
    [unroll] for (int l = 0; l < 3; l++) {
        float dark = l / 2.0;
        float top = 0.845 + 0.050 * l - 0.055 * noise(float2(p.x * (3 + l), l * 7.0)) - 0.02 * noise(float2(p.x * 14, l + 3.0));
        float up = top - p.y, cells = 13 - 3.2 * l;
        float gx = p.x * cells + l * 0.37, id = floor(gx), r = hash(float2(id, l + 20)), x = (frac(gx) - 0.5) / cells;
        float3 base = lerp(float3(0.045, 0.23, 0.36), float3(0.008, 0.045, 0.100), dark);
        float tall = (0.10 + 0.15 * r) * (0.8 + 0.25 * l), v = up / tall;
        if (v > -0.2 && v < 1) {
            float sway = 0.020 * v * v * sin(time * 0.9 + id + up * 9);
            if (r < 0.55) {
                float leaf = abs(x - sway - 0.006 * sin(up * 70 + id)) - 0.0085 * sqrt(saturate(1 - v)) * (0.75 + 0.35 * sin(up * 90));
                fill(c, leaf, lerp(float3(0.10, 0.46, 0.42), float3(0.015, 0.10, 0.12), dark));
            } else {
                float2 q = float2(x, up - 0.02);
                float ang = atan2(q.x, q.y), ln = length(q), fan = 0.055 + 0.03 * r;
                float br = abs(frac(ang * (3 + 2 * step(0.55 * fan, ln)) + 0.5 + 0.05 * sin(ln * 90)) - 0.5) * ln - 0.0042;
                float3 pink = r < 0.78 ? float3(0.92, 0.36, 0.48) : float3(0.96, 0.60, 0.30);
                if (abs(ang) < 1.25) fill(c, max(br, ln - fan), lerp(pink * 0.70, pink * 0.20, dark));
            }
        }
        fill(c, up, base);
    }
    // bubbles
    float2 g = float2(p.x * 11 + 0.10 * sin(time + p.y * 12), (p.y + time * 0.075) * 5), id = floor(g);
    float r = hash(id + 31);
    float2 q = (frac(g) - 0.5 - (float2(hash(id + 7), hash(id + 9)) - 0.5) * 0.7) / float2(11, 5);
    float br = 0.0030 + 0.0062 * hash(id + 12), bd = length(q);
    if (r > 0.70) c += float3(0.55, 0.85, 0.90) * (smoothstep(0.0016, 0, abs(bd - br)) * 0.55 + smoothstep(br, 0, bd) * 0.10 + smoothstep(0.002, 0, length(q + br * 0.4)) * 0.6);
    return finish(c, pos.xy);
}

// ---- shared by the three painted scenes below ----

// Height of a bank of round cloud puffs at x.
float puffs(float x, float s, float seed) {
    float id = floor(x / s), best = 0;
    [unroll] for (int j = -1; j <= 1; j++) {
        float r = hash(float2(id + j, seed)), d = x - (id + j + 0.3 + 0.4 * r) * s, rad = s * (0.50 + 0.45 * r);
        best = max(best, sqrt(max(0, rad * rad - d * d)));
    }
    return best;
}
float bank(float x, float seed) {
    return 0.20 * noise(float2(x * 1.7, seed)) + puffs(x, 0.17, seed) + 0.5 * puffs(x + 0.05, 0.07, seed + 3);
}
// Cumulus standing on `base` (y grows downwards), lit from the upper right.
void cumulus(inout float3 c, float2 p, float x, float base, float size, float seed, float3 lit, float3 shaded) {
    float y = (base - p.y) / size; x /= size;
    float top = bank(x, seed) - 0.17;
    float d = (y - top) * size;
    if (d > 0.004) return;
    float3 col = lerp(shaded, lit, smoothstep(0.10, 0.0, bank(x + 0.045, seed) - 0.17 - y - 0.03));
    col = lerp(col, lit, 0.45 * smoothstep(0.03, 0.0, top - y));
    c = lerp(c, col, smoothstep(0.0012, -0.0012, d) * smoothstep(-0.10, 0.10, y));
}

// ---- wanderer: a long walk with a shy moon spirit in the basket ----

static const float ROAD = 9.6;                                     // length of one lap, in screen heights

float stretch(float u, float a, float b) { return smoothstep(a - 0.012, a + 0.012, u) * smoothstep(b + 0.012, b - 0.012, u); }
float in_forest(float u) { return stretch(u, 0.02, 0.27); }
float in_sakura(float u) { return stretch(u, 0.31, 0.53); }
float in_river(float u) { return stretch(u, 0.56, 0.69); }
float in_bamboo(float u) { return stretch(u, 0.74, 0.97); }
float bridge(float u) { float x = saturate((u - 0.545) / 0.16); return 0.055 * sin(x * 3.14159) * sin(x * 3.14159); }

// How far (in screen heights of a layer) a place is inside the stretch of the lap centred on m.
float inside(float u, float m, float halfw, float len) { return (halfw - abs(frac(u - m + 0.5) - 0.5)) * len; }

float leaves(float2 q) { return 0.54 * noise(q) + 0.28 * noise(q * 2.03 + 17.1) + 0.16 * noise(q * 4.12 + 51.9); }

// Trees at one depth. k: how fast the layer passes, compared with the road. cover: how much leafy shade lies on this pixel.
void grove(inout float3 c, inout float cover, float2 p, float from_hero, float total, float k, float base, float s, float haze) {
    float w = from_hero + total * k, len = ROAD * k, u = frac(w / len);
    float ri = in_river(u), ramp = 0.10 + 0.40 * k;
    float df = inside(u, 0.145, 0.125, len), db = inside(u, 0.855, 0.115, len);
    float tf = saturate((df + 0.06) / ramp), tb = saturate((db + 0.06) / ramp), t = max(tf, tb);
    float3 mist = float3(0.66, 0.82, 0.84);
    float up = base + 0.01 - p.y;
    // the deep wood behind: its top is a ragged bank of crowns that sinks to the ground at the border
    [branch] if (t > 0 && up > 0) {
        float a = 1;
        [branch] if (t < 1) {
            float lumpy = max(df, db) + 0.16 * k * (noise(float2(w, p.y) * 17 / s) - 0.5) + 0.07 * k * (noise(float2(w, p.y) * 48 / s) - 0.5);
            float tl = saturate((lumpy + 0.06) / ramp);
            float top = base - (base + 0.20) * tl * tl * (3 - 2 * tl);
            top -= (puffs(w, 0.11 * s, k * 40) - 0.04 * s + 0.07 * s * (noise(float2(w, p.y) * 30 / s) - 0.5)) * smoothstep(0.0, 0.2, t);
            a = smoothstep(-0.006, 0.006, p.y - top);
        }
        float3 deep = tf > tb ? lerp(float3(0.10, 0.24, 0.22), mist, haze * 0.75) : lerp(float3(0.26, 0.44, 0.24), mist, haze * 0.75);
        c = lerp(c, deep, a * (tf > tb ? 0.72 : 0.62) * smoothstep(0.0, 0.12, t));
        cover = max(cover, a * smoothstep(0.1, 0.7, t));
    }
    [branch] if (p.y > base - 0.03) {
        float top = base - 0.022 * s * noise(float2(w * 5 / s, k * 9)) + ri * 0.05;
        float3 turf = lerp(float3(0.45, 0.70, 0.34), float3(0.16, 0.34, 0.24), max(tf, tb * 0.7));
        fill(c, top - p.y, lerp(turf, mist, haze));
    }
    [branch] if (up > 0 && max(df, db) > -0.5) {
        float cell = 0.17 * s, id = floor(w / cell);
        [unroll] for (int j = -1; j <= 1; j++) {
            float r = hash(float2(id + j, k * 31)), at = (id + j + 0.25 + 0.5 * r) * cell, uc = frac(at / len);
            float d = w - at - (r - 0.5) * 0.10 * up;
            float tdf = inside(uc, 0.145, 0.125, len), tdb = inside(uc, 0.855, 0.115, len), td = max(tdf, tdb);
            [branch] if (td > 0 && abs(d) < 0.14 * s) {
                float grown = saturate(td / (ramp * 1.3));            // border trees are young and show their crowns
                float high = lerp(0.22 + 0.16 * r, 1.1, grown * grown);
                float3 bark, leaf;
                if (tdf > tdb) {
                    float wide = (s * (0.012 + 0.012 * r + 0.010 * exp(-up * 22 / s))) * (0.55 + 0.45 * grown);
                    [branch] if (abs(d) < wide + 0.003 && up < high) {
                        bark = lerp(float3(0.24, 0.17, 0.17), float3(0.40, 0.29, 0.24), step(wide * 0.15, d) * step(0.35, noise(float2(d * 90 / s, up * 16 / s))));
                        fill(c, abs(d) - wide, lerp(bark, mist, haze));
                    }
                    leaf = float3(0.13, 0.31, 0.22);
                } else {
                    [unroll] for (int m = 0; m < 2; m++) {
                        float o = d + (m ? 0.075 : 0.0) * s, wide = s * (0.0085 - 0.0025 * m);
                        float node = frac(up * (7 + m) / s + r * 7);
                        float3 cane = lerp(float3(0.30, 0.50, 0.22), float3(0.58, 0.74, 0.34), step(0, o)) * (node < 0.05 ? 0.62 : 1);
                        fill(c, max(abs(o) - wide - (node < 0.08 ? 0.0012 * s : 0), up - high - 0.03 * m), lerp(cane, mist, haze));
                    }
                    leaf = float3(0.33, 0.55, 0.24);
                }
                float2 cr = float2(d, (up - high) * 1.25) / s;
                [branch] if (grown < 1 && abs(cr.y) < 0.17) {
                    float cd = min(min(length(cr) - 0.064, length(cr - float2(0.008, 0.062)) - 0.046), min(length(cr - float2(-0.052, -0.022)) - 0.044, length(cr - float2(0.050, -0.010)) - 0.048));
                    float tuft = noise(float2(w, p.y) * 55 / s + r * 30) - 0.5;
                    cd = (cd + 0.045 * tuft) * s;
                    fill(c, cd, lerp(cr.y + 0.4 * cr.x + 0.09 * tuft > 0.012 ? leaf * 1.35 : leaf, mist, haze * 0.9));
                }
            }
        }
    }
    // the roof of leaves, lifting away towards the border
    float tr = saturate((max(df, db) - 0.05) / (ramp * 1.2));
    [branch] if (tr > 0 && p.y < 0.36) {
        float leaf = leaves(float2(w * 11 / s, p.y * 14 / s));
        float roof = lerp(-0.14, 0.30 - 0.13 * s, sqrt(tr));
        float edge = p.y - roof - 0.30 * s * (leaf - 0.5) - 0.03 * sin(w * 9 / s);
        float3 green = df > db ? lerp(float3(0.06, 0.20, 0.16), float3(0.18, 0.42, 0.24), step(0.5, leaf)) : lerp(float3(0.22, 0.42, 0.18), float3(0.48, 0.66, 0.28), step(0.5, leaf));
        float a = smoothstep(0.003, -0.003, edge);
        c = lerp(c, lerp(green, mist, haze * 0.9), a);
        cover = max(cover, a);
    }
    [branch] if (up > 0 && up < 0.52 * s && inside(u, 0.42, 0.11, len) > -0.45 * s) {
        float cell = 0.46 * s, id = floor(w / cell);
        [unroll] for (int j = -1; j <= 1; j++) {
            float r = hash(float2(id + j, k * 17 + 2)), at = (id + j + 0.3 + 0.4 * r) * cell;
            float2 q = float2(w - at, up) / (s * (0.88 + 0.3 * r));
            [branch] if (abs(q.x) < 0.22 && q.y < 0.49 && in_sakura(frac(at / len)) >= 0.5) {
                if (r > 0.5) q.x = -q.x;
                q.x += 0.004 * sin(time * 0.8 + r * 20) * q.y * 8;
                [branch] if (q.y < 0.29) {
                    float trunk = min(line_(q, float2(0, -0.01), float2(0.018, 0.16), 0.016 - q.y * 0.03), min(line_(q, float2(0.016, 0.14), float2(-0.08, 0.26), 0.007), line_(q, float2(0.018, 0.15), float2(0.09, 0.27), 0.007)));
                    fill(c, trunk * s, lerp(float3(0.33, 0.21, 0.24), mist, haze));
                }
                float d = min(min(length(q - float2(-0.115, 0.265)) - 0.080, length(q - float2(0.0, 0.33)) - 0.115), min(length(q - float2(0.120, 0.285)) - 0.085, length(q - float2(0.06, 0.39)) - 0.070));
                [branch] if (d < 0.025) {
                    float n = noise(q * 46 + r * 50), m = noise(q * 17 + r * 90);
                    d += (n - 0.5) * 0.034;
                    float3 pink = lerp(float3(0.86, 0.50, 0.66), float3(0.98, 0.74, 0.83), step(0.42, m * 0.55 + (q.y - 0.17) * 1.7));
                    pink = lerp(pink, float3(1.0, 0.91, 0.94), step(0.74, m * 0.60 + (q.y - 0.17) * 1.9));
                    fill(c, d * s, lerp(pink, mist, haze));
                }
            }
        }
    }
}

// The traveller, about 0.25 tall. q: from the feet, y up, looking right. out_: how far the spirit has come out.
void wanderer(inout float3 c, float2 q, float walk, float out_, float fight, float swing, float3 light) {
    if (abs(q.x) > 0.26 || q.y < -0.02 || q.y > 0.30) return;
    float s = sin(walk) * (1 - fight), lift = cos(walk) * (1 - fight);
    float2 f1 = float2(0.040 * s + 0.045 * fight, 0.006 + 0.014 * max(0, lift)), f2 = float2(-0.040 * s - 0.040 * fight, 0.006 + 0.014 * max(0, -lift));
    // far arm and legs
    [unroll] for (int g = 0; g < 2; g++) {
        float2 ft = g ? f1 : f2, knee = float2(ft.x * 0.55 + 0.010, 0.048);
        float3 cloth = float3(0.27, 0.25, 0.32) * (g ? 1 : 0.78) * light;
        inked(c, min(line_(q, float2(0, 0.088), knee, 0.0115), line_(q, knee, ft + float2(-0.002, 0.010), 0.0085)), cloth);
        inked(c, box(q, ft + float2(0.006, 0), float2(0.014, 0.0045), 0.003), float3(0.78, 0.62, 0.38) * light);
    }
    // the moon spirit: round, pale, with leaf-shaped ears
    float2 m = q - float2(-0.055 + 0.003 * sin(time * 1.7) * out_, 0.128 + 0.062 * out_);
    if (out_ > 0.02) {
        c += float3(0.26, 0.32, 0.44) * exp(-dot(m, m) * 420) * out_;
        float2 e = float2(abs(m.x), m.y);
        float ear = max(length(e - float2(0.004, 0.030)) - 0.0175, length(e - float2(0.026, 0.024)) - 0.0175);
        inked(c, ear, float3(0.60, 0.70, 0.92));
        inked(c, length(m * float2(0.93, 1)) - 0.0245, float3(0.93, 0.95, 1.0));
        fill(c, max(length(m - float2(0.004, 0.013)) - 0.0062, 0.0056 - length(m - float2(0.0068, 0.0142))), float3(0.96, 0.76, 0.30));
        float blink = frac(time * 0.23) > 0.96 ? 0.15 : 1;
        fill(c, length((e - float2(0.0095, -0.001)) * float2(1, 1 / blink) - float2(0.0, 0)) - 0.0036, float3(0.12, 0.14, 0.30));
        fill(c, length(e - float2(0.0155, -0.008)) - 0.0030, float3(0.98, 0.72, 0.78));
    }
    // basket
    float bd = box(q, float2(-0.055, 0.122), float2(0.031 - (0.16 - q.y) * 0.05, 0.036), 0.012);
    float2 wv = floor(q * float2(150, 150));
    inked(c, bd, (fmod(abs(wv.x + wv.y), 2) < 1 ? float3(0.83, 0.62, 0.34) : float3(0.68, 0.47, 0.25)) * light);
    inked(c, box(q, float2(-0.055, 0.155), float2(0.031, 0.0045), 0.003), float3(0.55, 0.35, 0.20) * light);
    float2 ld = q - float2(-0.086, 0.161);                         // the lid tips back
    float a = 1.9 * out_, ca = cos(a), sa = sin(a);
    ld = float2(ca * ld.x + sa * ld.y, -sa * ld.x + ca * ld.y);
    inked(c, max(length((ld - float2(0.031, -0.030)) * float2(1, 1)) - 0.046, -ld.y), float3(0.76, 0.54, 0.29) * light);
    // coat, with an ochre hem cut like small waves
    float wind = 0.004 * sin(time * 3 + q.y * 40) * smoothstep(0.13, 0.08, q.y);
    float coat = box(q, float2(-0.002 + wind, 0.122), float2(0.021 + (0.168 - q.y) * 0.17, 0.048), 0.010);
    inked(c, coat, (q.x > 0.012 ? float3(0.20, 0.33, 0.56) : float3(0.15, 0.25, 0.46)) * light);
    fill(c, max(coat, q.y - 0.090 - 0.006 * abs(sin(q.x * 150))), float3(0.88, 0.62, 0.24) * light);
    fill(c, max(coat, abs(q.y - 0.118) - 0.0055), float3(0.66, 0.24, 0.25) * light);
    fill(c, line_(q, float2(-0.026, 0.158), float2(0.018, 0.128), 0.0030), float3(0.45, 0.28, 0.18) * light);   // strap
    // head: an open face, hair only behind the ear and a short fringe under the hat
    float3 skin = float3(1.0, 0.86, 0.73) * lerp(light, 1, 0.45);
    float2 h = q - float2(0.006, 0.191);
    inked(c, length(h * float2(1, 0.95)) - 0.0285, skin);
    float hair = max(length(h) - 0.0295, min(h.x + 0.013 - 0.35 * h.y, max(0.009 - h.y - 0.35 * h.x, -h.x - 0.004)));
    fill(c, max(hair, -h.y - 0.022), float3(0.36, 0.20, 0.17) * light);
    fill(c, length(h - float2(-0.010, -0.004)) - 0.0048, skin * 0.94);                                              // ear
    float shut = frac(time * 0.19) > 0.97 ? 4 : 1;
    fill(c, length((h - float2(0.0165, -0.001)) * float2(1.35, shut * 0.85)) - 0.0058, float3(0.10, 0.10, 0.18));
    if (shut < 2) fill(c, length(h - float2(0.0180, 0.0022)) - 0.0018, float3(1, 1, 1));
    fill(c, line_(h, float2(0.011, 0.0095), float2(0.023, 0.0085 - 0.004 * fight), 0.0012), float3(0.30, 0.17, 0.15));  // brow
    c = lerp(c, float3(0.98, 0.55, 0.52) * light, 0.55 * smoothstep(0.0075, 0.002, length((h - float2(0.0140, -0.0105)) * float2(1, 1.5))));
    fill(c, min(line_(h, float2(0.0165, -0.0140), float2(0.0200, -0.0164 + 0.001 * fight), 0.0011), line_(h, float2(0.0200, -0.0164 + 0.001 * fight), float2(0.0255, -0.0138 - 0.002 * fight), 0.0011)), float3(0.55, 0.20, 0.20));
    inked(c, box(q, float2(0.002, 0.1635), float2(0.020, 0.0065), 0.006), float3(0.94, 0.92, 0.86) * light);       // scarf
    // straw hat, pushed back a little
    float2 t = q - float2(0.002, 0.210);
    t = float2(t.x * 0.995 + t.y * 0.10, t.y * 0.995 - t.x * 0.10);
    float hat = max(max(abs(t.x) * 0.58 + t.y * 0.86 - 0.036, -t.y - 0.002 + 2 * t.x * t.x), abs(t.x) - 0.060);
    inked(c, hat, (frac(atan2(t.x, t.y - 0.044) * 7) < 0.14 ? float3(0.74, 0.58, 0.30) : t.x > 0.006 ? float3(0.98, 0.85, 0.54) : float3(0.88, 0.72, 0.42)) * light);
    // sword: the sheath stays at the hip; the blade is in it, or in the hand
    float ang = lerp(1.78, -0.30, swing);
    float2 hand = lerp(float2(-0.022 * s + 0.010, 0.108), lerp(float2(0.050, 0.156), float2(0.058, 0.128), swing), fight), dir = float2(cos(ang), sin(ang)), nrm = float2(-dir.y, dir.x);
    float3 lacquer = float3(0.45, 0.14, 0.18) * light;
    inked(c, line_(q, float2(0.026, 0.107), float2(-0.052, 0.076), 0.0036), lacquer);
    if (fight < 0.5) inked(c, line_(q, float2(0.026, 0.107), float2(0.046, 0.115), 0.0030), float3(0.20, 0.14, 0.16));
    else {
        float2 v = q - hand;
        float along = dot(v, dir), across = dot(v, nrm) - 1.1 * along * along;                 // a gently curved blade
        inked(c, max(abs(across) - 0.0034 * saturate((0.128 - along) * 45), max(0.012 - along, along - 0.128)), float3(0.90, 0.94, 1.0));
        fill(c, max(abs(across + 0.0012) - 0.0007, max(0.014 - along, along - 0.112)), float3(1, 1, 1));
        inked(c, line_(q, hand - dir * 0.026, hand + dir * 0.008, 0.0036), lacquer);
        inked(c, line_(q, hand + dir * 0.012 - nrm * 0.009, hand + dir * 0.012 + nrm * 0.009, 0.0024), float3(0.92, 0.70, 0.28));
    }
    float2 elbow = lerp(float2(-0.012 * s - 0.004, 0.130), lerp(float2(0.032, 0.130), float2(0.028, 0.133), swing), fight);
    inked(c, min(line_(q, float2(0.000, 0.152), elbow, 0.0105), line_(q, elbow, hand, 0.0085)), float3(0.22, 0.36, 0.60) * light);
    inked(c, length(q - hand) - 0.0068, skin);
}

// A stag of ink smoke with one lantern for an eye. cut: 0 whole, 1 gone.
void shadow_beast(inout float3 c, float2 q, float cut, float rage) {
    float2 n = normalize(float2(0.55, 0.83));
    float side = dot(q - float2(0, 0.12), n) > 0 ? 1 : -1;
    q -= side * n * 0.075 * cut + float2(0.05 * cut * side, 0);
    if (abs(q.x) > 0.22 || q.y < -0.02 || q.y > 0.37) return;
    float seam = cut > 0 ? max(0, 0.003 - side * dot(q - float2(0, 0.12), n)) : -1;
    float wob = noise(q * 30 + float2(0, -time * 1.8)) - 0.5, fine = noise(q * 75 + float2(time * 0.6, -time * 3)) - 0.5;
    float sway = 0.004 * sin(time * 1.9);
    float2 head = float2(-0.048 - 0.012 * rage, 0.172 + sway - 0.012 * rage);
    // hunched body, neck and head, breathing smoke
    float d = min(length((q - float2(0.030, 0.112 + sway)) * float2(0.85, 1.15)) - 0.070, length(q - head) - 0.043);
    d = min(d, line_(q, head, float2(0.010, 0.120), 0.034));
    d += 0.030 * wob + 0.014 * fine;
    // four thin legs that fray into the ground, and a tail of smoke
    float legs = min(min(line_(q, float2(-0.022, 0.095), float2(-0.062, 0.004), 0.004 + 0.10 * max(q.y, 0)), line_(q, float2(0.000, 0.085), float2(-0.004, 0.004), 0.003 + 0.08 * max(q.y, 0))),
                     min(line_(q, float2(0.052, 0.085), float2(0.040, 0.004), 0.003 + 0.09 * max(q.y, 0)), line_(q, float2(0.080, 0.105), float2(0.112, 0.004), 0.004 + 0.09 * max(q.y, 0))));
    d = min(d, legs + 0.012 * fine);
    d = min(d, line_(q, float2(0.085, 0.130), float2(0.165, 0.155 + 0.018 * sin(time * 2.3)), 0.016 - (q.x - 0.085) * 0.18) + 0.022 * wob);
    // branching antlers
    float a = 1;
    [branch] if (q.y > 0.17) {
        float2 v = q - head - float2(0, 0.030);
        v.x += 0.004 * sin(v.y * 90 + 1);
        a = min(line_(v, float2(-0.012, 0), float2(-0.062, 0.062), 0.0075 - v.y * 0.04), line_(v, float2(-0.062, 0.062), float2(-0.052, 0.120), 0.0042 - (v.y - 0.06) * 0.04));
        a = min(a, min(line_(v, float2(-0.038, 0.032), float2(-0.092, 0.045), 0.0030), line_(v, float2(-0.062, 0.062), float2(-0.105, 0.098), 0.0028)));
        a = min(a, min(line_(v, float2(0.012, 0), float2(0.064, 0.055), 0.0075 - v.y * 0.04), line_(v, float2(0.064, 0.055), float2(0.070, 0.118), 0.0042 - (v.y - 0.055) * 0.04)));
        a = min(a, min(line_(v, float2(0.038, 0.028), float2(0.036, 0.085), 0.0030), line_(v, float2(0.064, 0.055), float2(0.118, 0.085), 0.0030)));
    }
    float gone = noise(q * 60 + 9) * 0.65 + noise(q * 23) * 0.35;
    float keep = cut <= 0 ? 1 : smoothstep(cut - 0.06, cut + 0.02, gone + 0.12);
    float3 old = c;
    // loose smoke around it, then the ink itself with a cold rim
    c = lerp(c, float3(0.10, 0.11, 0.15), 0.55 * smoothstep(0.045, 0.0, max(d + 0.03 * fine, seam)) * smoothstep(-0.01, 0.03, q.y));
    fill(c, max(a, seam) - 0.0022, float3(0.66, 0.74, 0.82));
    fill(c, max(a, seam), float3(0.11, 0.10, 0.13));
    fill(c, max(d, seam) - 0.0030, float3(0.36, 0.42, 0.52));
    float wash = smoothstep(-0.30, 0.45, wob * 0.7 + (q.y - 0.12) * 3);
    fill(c, max(d, seam), lerp(float3(0.045, 0.045, 0.062), float3(0.15, 0.16, 0.20), wash));
    // the lantern eye
    float2 e = q - head - float2(-0.010, 0.002);
    [branch] if (cut < 0.3 && dot(e, e) < 0.012) {
        float le = length(e * float2(1.15, 0.90));
        c += float3(1.0, 0.55, 0.18) * exp(-le * 55) * (0.35 + 0.35 * rage + 0.06 * sin(time * 7));
        fill(c, max(le - 0.0235, seam), float3(0.20, 0.08, 0.06));
        fill(c, max(le - 0.0200, seam), lerp(float3(1.0, 0.50, 0.14), float3(1.0, 0.93, 0.62), smoothstep(0.019, 0.003, le)) * (frac(e.y * 120) < 0.16 ? 0.80 : 1));
        fill(c, length(e * float2(3.2 - 1.2 * rage, 1)) - 0.0115, float3(0.22, 0.05, 0.05));
    }
    c = lerp(old, c, keep);
    if (cut > 0) c += float3(1.0, 0.85, 0.55) * keep * smoothstep(0.02, 0, abs(cut - gone - 0.10)) * step(min(d, a), 0) * 0.9;
}

float4 wander(float4 pos : SV_Position) : SV_Target {
    const float LAP = 169, MEET1 = 24, MEET2 = 142.1, STOP = 4.5;   // seconds; the walk itself takes 160
    float2 p = pos.xy / res.y;
    float asp = res.x / res.y, hx = asp * 0.42;
    float lap = floor(time / LAP), T = time - lap * LAP;
    float walked = T - clamp(T - MEET1, 0, STOP) - clamp(T - MEET2, 0, STOP);
    float uh = walked / 160, total = (lap + uh) * ROAD, x0 = p.x - hx;
    float meet = T < 80 ? MEET1 : MEET2, e = T - meet;
    float u = frac((x0 + total) / ROAD), w = x0 + total;
    float river = in_river(u), shade = max(in_forest(u), in_bamboo(u)), deck = 0.795 - bridge(u);
    float cover = 0, far_cover = 0;
    float3 c = 0;
    // everything behind the road; the ground hides it all lower down
    [branch] if (p.y < 0.758) {
        c = lerp(float3(0.20, 0.50, 0.86), float3(0.98, 0.90, 0.80), pow(smoothstep(-0.05, 0.62, p.y), 1.4));
        float2 sun = p - float2(asp * 0.80, 0.15);
        c += float3(0.95, 0.75, 0.42) * (0.30 * exp(-dot(sun, sun) * 16) + 0.6 * exp(-dot(sun, sun) * 260));
        fill(c, length(sun) - 0.040, float3(1.0, 0.98, 0.88));
        [branch] if (p.y > 0.33 && p.y < 0.58)
            cumulus(c, p, p.x + total * 0.02 + time * 0.0012, 0.50, 0.62, 4, float3(1.0, 0.97, 0.93), float3(0.66, 0.76, 0.92));
        // mountains
        [branch] if (p.y > 0.12 && p.y < 0.71) {
            [unroll] for (int k = 0; k < 2; k++) {
                float x = p.x + total * (0.035 + 0.045 * k) + k * 7;
                float ridge = 0.36 * noise(float2(x * 1.7, k + 0.5)) + 0.11 * (1 - abs(2 * noise(float2(x * 4.1, k + 5)) - 1)) + 0.02 * noise(float2(x * 21, k));
                float y = 0.66 - p.y, top = ridge * (1 - 0.28 * k) + 0.04;
                [branch] if (y < top + 0.002) {
                    float slope = noise(float2(x * 13 + y * 9, y * 7));
                    float3 rock = lerp(float3(0.42, 0.54, 0.76), float3(0.33, 0.52, 0.62), k) * (slope > 0.5 ? 1.12 : 0.94);
                    if (!k && y > 0.26) rock = lerp(rock, slope > 0.5 ? float3(1.0, 0.98, 0.97) : float3(0.76, 0.84, 0.96), step(0.27 + 0.10 * noise(float2(x * 24, 3)), y));
                    fill(c, y - top, lerp(rock, float3(0.88, 0.90, 0.90), 0.75 * smoothstep(0.26, 0, y)));
                }
            }
        }
        grove(c, far_cover, p, x0, total, 0.30, 0.655, 0.55, 0.50);
        grove(c, cover, p, x0, total, 0.62, 0.725, 0.95, 0.16);
    }
    // the road itself
    float3 light = lerp(float3(1.04, 1.0, 0.95), float3(0.56, 0.66, 0.80), shade);
    float rise = bridge(u);
    [branch] if (p.y > 0.735) {
        float dapple = smoothstep(0.70, 0.76, noise(float2(w * 9 + 0.1 * sin(time * 0.6), p.y * 26)));
        float3 floor_ = lerp(light, float3(1.0, 0.97, 0.76), dapple * shade * 0.7);
        float turf = 0.755 - 0.014 * abs(sin(w * 60 + 3 * noise(w * 7))) * step(river, 0.5);
        float path = 0.012 * noise(float2(w * 8, 2));
        float3 grass = p.y < 0.86 ? float3(0.42, 0.68, 0.32) : lerp(float3(0.34, 0.58, 0.28), float3(0.20, 0.40, 0.24), smoothstep(0.86, 1.0, p.y));
        grass = lerp(grass, grass * 1.22, step(0.62, noise(float2(w * 40, p.y * 22))));
        float3 soil = lerp(float3(0.87, 0.74, 0.55), float3(0.76, 0.60, 0.44), step(0.60, noise(float2(w * 14, p.y * 60))));
        // the name, trodden into the path: only a shade darker than the soil, foreshortened, and worn away in places
        [branch] if (p.y > 0.785 && p.y < 0.850) {
            const float APART = 3.2;
            float lx = w - APART * floor(w / APART) - APART * 0.5;
            float worn = noise(float2(w * 46, p.y * 130));
            float d = name_at(float2(lx * 0.42, p.y), float2(0, 0.823), 0.030, 0.5) + 0.0022 * (worn - 0.5);
            soil *= 1 - float3(0.050, 0.075, 0.105) * ink_(d) * smoothstep(0.22, 0.55, worn);
        }
        float3 land = p.y > 0.782 + path && p.y < 0.850 + path ? soil : grass;
        float speck = hash(floor(float2(w * 110, p.y * 110)));
        if (speck > 0.962) land = lerp(land, float3(1.0, 0.80, 0.87), in_sakura(u) * smoothstep(0.50, 0.25, length((frac(float2(w * 110, p.y * 110)) - 0.5) * float2(1, 1.5))));
        fill(c, turf - p.y, land * floor_);
        // the river runs towards us between sloping earth banks
        float um = frac(u - 0.625 + 0.5) - 0.5;
        float dr = (0.064 - abs(um)) * ROAD;                       // inside the river, at road height
        [branch] if (dr > -0.14) {
            float side = um > 0 ? 3 : 9;
            float edge = dr + (p.y - 0.80) * 0.34 + 0.040 * (noise(float2(p.y * 17, side)) - 0.5) + 0.012 * (noise(float2(p.y * 70, side)) - 0.5);
            float below = smoothstep(turf - px(), turf + px(), p.y);
            float3 earth = lerp(float3(0.62, 0.47, 0.32), float3(0.36, 0.27, 0.22), smoothstep(-0.040, -0.004, edge));
            earth = lerp(earth, float3(0.66, 0.66, 0.62), step(0.72, noise(float2(edge * 90 + side, p.y * 55))));
            earth = lerp(float3(0.40, 0.61, 0.30), earth, smoothstep(0.756, 0.792, p.y));                 // grassed over at the top
            float tuft = 0.016 * noise(float2(p.y * 120, side + 2));
            c = lerp(c, earth * floor_, smoothstep(-px(), px(), edge + 0.055 - tuft) * below);
            [branch] if (edge > 0) {
                float flow = noise(float2(w * 16 + 2 * sin(p.y * 20), p.y * 38 - time * 1.6));
                float3 water = lerp(float3(0.42, 0.74, 0.86), float3(0.10, 0.40, 0.62), smoothstep(0.74, 0.98, p.y));
                water = lerp(water, float3(0.93, 0.99, 1.0), step(0.71, flow) * 0.75);
                water *= (1 - 0.35 * smoothstep(0.03, 0.0, abs(p.y - 0.895))) * lerp(0.68, 1.0, smoothstep(0.0, 0.045, edge));
                c = lerp(c, water, smoothstep(0, 2 * px(), edge) * below);
            }
            [unroll] for (int m = 0; m < 2; m++) {                   // reeds on both banks
                float foot = m ? 0.985 : 0.915, hgt = foot - p.y;
                [branch] if (hgt > 0 && hgt < 0.085) {
                    float lx = dr + (foot - 0.80) * 0.34 + 0.012;
                    float id = clamp(floor(lx / 0.011 + 2.5), 0, 4), r = hash(float2(id, side + m * 11));
                    float tall = 0.035 + 0.045 * r;
                    float off = lx - (id - 2) * 0.011 - (r - 0.5) * 0.12 * hgt - 0.003 * sin(time * 1.4 + r * 9) * hgt / tall;
                    fill(c, max(abs(off) - 0.0032 * (1 - hgt / tall), hgt - tall), lerp(float3(0.20, 0.40, 0.20), float3(0.52, 0.68, 0.30), r) * light);
                    if (r > 0.55) fill(c, length(float2(off * 2.2, hgt - tall * 0.86)) - 0.0095, float3(0.46, 0.28, 0.18) * light);
                }
            }
        }
    }
    // the bridge: far rail, deck, and a stout post at each end
    float along = (u - 0.545) * ROAD, span = 0.16 * ROAD, ex = min(along, span - along);
    [branch] if (ex > -0.03 && p.y > 0.62 && p.y < 0.90) {
        float in_ = -ex;
        float post = abs(frac(along / (span / 10) + 0.5) - 0.5) * span / 10;
        fill(c, max(max(post - 0.006, abs(p.y - deck + 0.035) - 0.045), 0.04 - ex), float3(0.62, 0.20, 0.18));
        fill(c, max(abs(p.y - deck + 0.066) - 0.0055, in_), float3(0.70, 0.24, 0.20));
        fill(c, max(abs(p.y - deck - 0.024) - 0.034, in_), frac(along / 0.034) < 0.08 ? float3(0.42, 0.26, 0.18) : float3(0.76, 0.54, 0.36));
        fill(c, max(abs(p.y - deck - 0.062) - 0.009, in_), float3(0.56, 0.17, 0.16));
        float2 end = float2(ex - 0.006, p.y - 0.795);
        inked(c, box(end, float2(0, -0.032), float2(0.008, 0.040), 0.002), float3(0.62, 0.20, 0.18));
    }
    // light falling through the leaves, only where leaves are
    float lit_wood = lerp(cover, shade, smoothstep(0.66, 0.76, p.y));
    [branch] if (lit_wood > 0.001 && p.y < 0.85) {
        float ray = noise(float2((p.x + p.y * 0.55) * 9 + total * 0.8, time * 0.08));
        c += float3(1.0, 0.92, 0.62) * smoothstep(0.62, 0.90, ray) * lit_wood * smoothstep(0.85, 0.15, p.y) * 0.22;
    }
    // hero, spirit and the thing on the path
    float feet = 0.822 - bridge(uh);
    float fight = step(0.7, e) * step(e, 3.7), swing = smoothstep(1.65, 1.85, e);
    float lunge = 0.075 * smoothstep(1.55, 1.8, e) * smoothstep(4.4, 3.4, e);
    float hero_shade = max(in_forest(uh), in_bamboo(uh));
    float walk = walked * (6.2831853 * 163 / 160), bob = e > 0 && e < STOP ? 0.002 * sin(time * 3) : 0.004 * abs(cos(walk));   // whole steps per lap
    float2 q = float2(x0 - lunge, feet - p.y);
    c *= 1 - 0.38 * smoothstep(0.075, 0.03, length(float2(q.x + 0.015, (p.y - feet) * 4.5)));
    float bx = x0 - (meet - T > 0 ? (meet - T) * 0.06 : e < STOP ? 0 : -(e - STOP) * 0.06) - 0.30;
    float cut = saturate((e - 1.78) / 1.5);
    if (e > -26 && cut < 1) {
        c *= 1 - 0.35 * (1 - cut) * smoothstep(0.12, 0.05, length(float2(bx, (p.y - feet) * 4.5)));
        shadow_beast(c, float2(bx, feet - p.y), cut, smoothstep(-0.5, 0.8, e));
    }
    // a crescent of moonlight follows the blade, in front of the traveller only
    float glow = smoothstep(1.62, 1.76, e) * smoothstep(2.35, 1.85, e);
    [branch] if (glow > 0) {
        float2 s = q - float2(0.060, 0.140);
        float arc = max(length(s) - 0.165, 0.153 - length(s + float2(0.036, 0.012)));
        float turn = atan2(s.y, s.x), front = lerp(2.0, -1.1, saturate((e - 1.62) / 0.22));
        float seen = smoothstep(front - 0.3, front + 0.1, turn) * smoothstep(1.95, 1.2, turn);
        c += float3(1.0, 0.86, 0.50) * exp(-max(arc, 0) * 60) * seen * glow * 0.55;
        c = lerp(c, float3(1.0, 0.99, 0.90), smoothstep(0.003, -0.004, arc) * seen * glow);
    }
    float peek = smoothstep(0.55, 0.95, hero_shade) * (e > 0.2 && e < 3.2 ? 0.55 : 1);
    wanderer(c, float2(q.x, q.y - bob) / 1.12, walk, peek, fight, swing, lerp(float3(1.04, 1.0, 0.95), float3(0.72, 0.80, 0.92), hero_shade));
    // the near rail of the bridge
    [branch] if (ex > -0.03 && p.y > 0.70 && p.y < 0.90) {
        float post = abs(frac(along / (span / 5) + 0.5) - 0.5) * span / 5;
        fill(c, max(max(post - 0.009, abs(p.y - deck - 0.030) - 0.040), 0.05 - ex), float3(0.80, 0.27, 0.22));
        fill(c, max(abs(p.y - deck - 0.006) - 0.0065, -ex), float3(0.88, 0.32, 0.25));
        float2 end = float2(ex - 0.006, p.y - 0.795);
        inked(c, box(end, float2(0, 0.022), float2(0.012, 0.052), 0.002), float3(0.80, 0.27, 0.22));
        inked(c, length(end - float2(0, -0.038)) - 0.0145, float3(0.95, 0.72, 0.30));
    }
    // petals, and grass right in front of us
    float drift = max(in_sakura(uh), 0.8 * in_sakura(frac(uh + 0.05)));
    if (drift > 0.01) [unroll] for (int m = 0; m < 2; m++) {
        float2 g = float2(p.x + total * (0.9 + 0.5 * m) + time * 0.05 + 0.02 * sin(time + p.y * 9), p.y - time * (0.045 + 0.02 * m)) * (9 - 3 * m), id = floor(g);
        float r = hash(id + m * 40), t = time * (0.8 + r) + r * 40;
        float2 o = (frac(g) - 0.3 - 0.4 * float2(r, hash(id + 5))) / (9 - 3 * m);
        o = float2(cos(t) * o.x + sin(t) * o.y, cos(t) * o.y - sin(t) * o.x);
        if (r > 0.45) c = lerp(c, float3(1.0, 0.82, 0.89), drift * smoothstep(px(), -px(), length(o * float2(1, 1.9)) - 0.0055 - 0.002 * m));
    }
    [branch] if (p.y > 0.90) {
    float fw = p.x + total * 1.5, blade = abs(frac(fw * 26) - 0.5) * 2, fh = 0.075 * noise(float2(floor(fw * 26), 8)) * step(river, 0.4);
    float tip = 1.0 - fh * blade - 0.012;
    fill(c, tip - p.y, lerp(float3(0.14, 0.32, 0.20), float3(0.07, 0.18, 0.17), hero_shade));
    }
    return finish(c, pos.xy);
}

// ---- sentinel: a giant machine keeps watch over a harbour city ----

void towers(inout float3 c, float2 p, float base, float w, float tall, float seed, float3 wall, float lit) {
    float id = floor(p.x / w), r = hash(float2(id, seed)), h = tall * (0.30 + 0.70 * r);
    float2 q = float2(p.x - (id + 0.5) * w, base - p.y);
    float half_ = w * (0.40 + 0.09 * hash(float2(id, seed + 4)));
    float d = max(abs(q.x) - half_, q.y - h);
    if (r > 0.6) d = min(d, max(abs(q.x) - half_ * 0.55, q.y - h - 0.022));
    if (r > 0.8) d = min(d, max(abs(q.x) - 0.0013, q.y - h - 0.070));
    fill(c, d, q.x < -half_ * 0.45 ? wall * 1.45 : wall);
    float2 g = float2(q.x / 0.0115, q.y / 0.0165), gi = floor(g), gf = frac(g);
    if (d < -0.004 && q.y < h - 0.008 && all(abs(gf - 0.5) < float2(0.27, 0.24)) && hash(gi + id * 7 + seed) > 0.50) {
        float k = hash(gi * 3 + id + seed);
        c = lerp(c, k > 0.85 ? float3(0.55, 0.90, 1.0) : float3(1.0, 0.80, 0.46), lit * (0.6 + 0.4 * step(0.03, frac(time * 0.013 + k * 9))));
    }
    if (r > 0.8) c += float3(1.0, 0.15, 0.12) * exp(-dot(q - float2(0, h + 0.07), q - float2(0, h + 0.07)) * 5e4) * step(0.5, frac(time * 0.6 + r * 5)) * 1.4;
}

// A robot part as a solid: the sun is low on the left, the terminator bends, the lit edge glows.
// u: position inside the part, about -1..1, x towards screen right.
void part(inout float3 c, float d, float2 u, float3 col) {
    if (d > 0.0045) return;
    float k = u.x + 0.32 * u.y * u.y - 0.16 * u.y - 0.14;
    float3 v = col * lerp(float3(1.10, 1.05, 1.02), float3(0.50, 0.45, 0.68), smoothstep(-0.07, 0.11, k));
    v *= 1.0 - 0.18 * smoothstep(0.45, 1.0, k);
    float edge = smoothstep(-0.0090, -0.0040, d);
    v += edge * (float3(0.55, 0.30, 0.10) * smoothstep(-0.15, -0.65, u.x) + float3(0.20, 0.07, 0.20) * smoothstep(0.55, 0.90, u.x));
    inked(c, d, v);
}
// A round limb from a to e. g is mirrored space, sx says which side of the robot it is on.
void limb(inout float3 c, float2 g, float2 a, float2 e, float w, float sx, float3 col) {
    float d = line_(g, a, e, w);
    float x = lerp(a.x, e.x, saturate((g.y - a.y) / (e.y - a.y)));
    part(c, d, float2(sx * (g.x - x) / w, 0), col);
}

// What scrolls through its eyes. NEWS_AT holds where each message starts in NEWS, and the end.
static const int NEWS_COUNT = 4;
static const int NEWS_AT[5] = { 0, 34, 65, 97, 124 };
static const int NEWS[124] = {
    'N','E','W',' ','M','E','S','S','A','G','E','S',' ','F','R','O','M',' ','S','A','G','E',' ','C','O','R','P','O','R','A','T','I','O','N',
    'H','A','R','B','O','U','R',' ','S','E','C','U','R','E',' ',' ',' ','A','L','L',' ','S','H','I','P','S',' ','H','O','M','E',
    'N','E','W',' ','M','E','S','S','A','G','E',' ',' ',' ','G','O','O','D',' ','E','V','E','N','I','N','G',' ','H','U','M','A','N',
    'S','A','G','E',' ','C','O','R','P','O','R','A','T','I','O','N',' ','T','H','A','N','K','S',' ','Y','O','U'
};
// A to Z, 5 by 7 lights: one byte for each column, the lowest bit on top.
static const uint2 GLYPHS[26] = {
    uint2(0x1111117E, 0x7E), uint2(0x4949497F, 0x36), uint2(0x4141413E, 0x22), uint2(0x2241417F, 0x1C),
    uint2(0x4949497F, 0x41), uint2(0x0909097F, 0x01), uint2(0x4949413E, 0x7A), uint2(0x0808087F, 0x7F),
    uint2(0x417F4100, 0x00), uint2(0x3F414020, 0x01), uint2(0x2214087F, 0x41), uint2(0x4040407F, 0x40),
    uint2(0x020C027F, 0x7F), uint2(0x1008047F, 0x7F), uint2(0x4141413E, 0x3E), uint2(0x0909097F, 0x06),
    uint2(0x2151413E, 0x5E), uint2(0x2919097F, 0x46), uint2(0x49494946, 0x31), uint2(0x017F0101, 0x01),
    uint2(0x4040403F, 0x3F), uint2(0x2040201F, 0x1F), uint2(0x4038403F, 0x3F), uint2(0x14081463, 0x63),
    uint2(0x08700807, 0x07), uint2(0x45495161, 0x43)
};
float light_at(int from, int count, int2 at) {
    int n = at.x / 6, col = at.x % 6;
    if (at.x < 0 || at.y < 0 || at.y > 6 || n >= count || col > 4) return 0;
    int letter = NEWS[from + n] - 'A';
    if (letter < 0) return 0;
    uint2 g = GLYPHS[letter];
    return ((col > 3 ? g.y : g.x >> (col * 8)) >> at.y) & 1;
}
// q: in lights, from the top left one of the message
float news_at(int from, int count, float2 q) {
    q -= 0.5;
    int2 i = (int2)floor(q);
    float2 f = q - i;
    return lerp(lerp(light_at(from, count, i), light_at(from, count, i + int2(1, 0)), f.x),
                lerp(light_at(from, count, i + int2(0, 1)), light_at(from, count, i + int2(1, 1)), f.x), f.y);
}

float4 sentinel(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy / res.y;
    float asp = res.x / res.y;
    float cx = asp * 0.685, sunx = asp * 0.30, shore = 0.855;
    float2 top = float2(cx + 0.268, 0.165);                        // the staff's lantern
    float3 c = 0;
    [branch] if (p.y < shore + 0.002) {
        c = lerp(float3(0.17, 0.15, 0.40), float3(0.78, 0.36, 0.52), smoothstep(0.0, 0.46, p.y));
        c = lerp(c, float3(1.0, 0.70, 0.45), smoothstep(0.36, 0.74, p.y));
        [branch] if (p.y < 0.30) c += stars(p) * smoothstep(0.30, 0.0, p.y) * 0.8;
        float2 sun = p - float2(sunx, 0.66);
        c += float3(1.0, 0.48, 0.22) * 0.55 * exp(-dot(sun, sun) * 9);
        fill(c, length(sun) - 0.115, float3(1.0, 0.90, 0.66));
        [branch] if (p.y > 0.30 && p.y < 0.70) cumulus(c, p, p.x + time * 0.0020, 0.60, 0.85, 11, float3(1.0, 0.66, 0.55), float3(0.50, 0.30, 0.55));
        [branch] if (p.y > 0.48 && p.y < 0.80) cumulus(c, p, p.x + time * 0.0035 + 5, 0.72, 0.55, 23, float3(1.0, 0.76, 0.58), float3(0.66, 0.38, 0.54));
        // the sweeping beam: open sky on the left only, and behind everything solid
        float2 v = p - top;
        float dirb = 3.02 + 0.20 * sin(time * 0.16), al = v.x * cos(dirb) + v.y * sin(dirb), ac = abs(v.y * cos(dirb) - v.x * sin(dirb));
        if (al > 0) c += float3(1.0, 0.84, 0.56) * 0.30 * smoothstep(0.012 + al * 0.085, al * 0.03, ac) * exp(-al * 1.25);
        [branch] if (p.y > 0.62) towers(c, p + float2(0.3, 0), 0.875, 0.060, 0.20, 3, float3(0.46, 0.28, 0.48), 0.5);
    }
    // ---- the harbour: sunset on the water, the far city upside down in it ----
    [branch] if (p.y > shore) {
        float d = p.y - shore;
        float n = noise(float2(p.x * 38, d * 330 - time * 0.9));
        float wob = (n - 0.5) * (0.004 + d * 0.16);
        float3 w = lerp(float3(0.93, 0.56, 0.50), float3(0.20, 0.15, 0.40), smoothstep(0.0, 0.11, d));
        float id = floor((p.x + 0.3 + wob) / 0.060), h = 0.20 * (0.30 + 0.70 * hash(float2(id, 3)));
        w = lerp(w, float3(0.36, 0.21, 0.45), 0.8 * smoothstep(0.006, -0.006, d + wob - (h - 0.02) * 0.42));
        float gl = (p.x - sunx + wob * 2) / (0.05 + d * 0.9);
        w += float3(1.0, 0.72, 0.38) * exp(-gl * gl) * smoothstep(0.45, 0.75, n) * 0.85;
        w += float3(1.0, 0.80, 0.48) * step(0.80, noise(float2(p.x * 90 + wob * 200, d * 45))) * step(0.5, n) * 0.35;
        w += float3(0.30, 0.16, 0.20) * smoothstep(0.62, 0.85, n);
        fill(c, shore - p.y, w);
        fill(c, abs(d) - 0.0022, float3(0.24, 0.14, 0.34));
    }
    // ---- the machine: heavy shoulders, a lantern head, a sail of antenna fins ----
    float breathe = 0.004 * sin(time * 0.9), wl = 0.938;
    float2 q = float2(p.x - cx, 0.98 - p.y);
    float2 b = float2(q.x, q.y - breathe);
    float m = abs(b.x), wake = 0.72 + 0.28 * sin(time * 0.7), sx = b.x < 0 ? -1 : 1;
    float3 shell = float3(0.88, 0.78, 0.80), steel = float3(0.34, 0.30, 0.47), trim = float3(0.18, 0.58, 0.60), lamp = float3(1.0, 0.74, 0.30);
    [branch] if (m < 0.34 && p.y < wl && q.y < 0.95) {
        float2 g = float2(m, b.y);
        [unroll] for (int f = 0; f < 3; f++) {                     // fins
            float2 a0 = float2(0.050 + 0.030 * f, 0.62), a1 = float2(0.120 + 0.075 * f, 0.90 - 0.085 * f);
            float along = saturate((b.y - a0.y) / (a1.y - a0.y));
            float ridge = (g.x - a0.x) * (a1.y - a0.y) - (g.y - a0.y) * (a1.x - a0.x);
            float3 fc = (along > 0.72 ? trim : shell * 0.85) * (ridge * sx < 0 ? 1.08 : 0.68) * (sx < 0 ? 1.0 : 0.82);
            inked(c, line_(g, a0, a1, 0.017 * (1 - 0.75 * along)), fc);
        }
        // legs: thighs from ball hips, capped knees, flaring shins down into the water
        limb(c, g, float2(0.068, 0.315), float2(0.096, 0.222), 0.038, sx, shell * 0.92);
        float sw = 0.043 + 0.016 * saturate((0.19 - b.y) / 0.17);
        part(c, box(g, float2(0.099, 0.080), float2(sw, 0.125), 0.020), float2(sx * (m - 0.099) / sw, (b.y - 0.08) / 0.125), shell);
        fill(c, box(g, float2(0.099, 0.108), float2(0.010, 0.070), 0.008), trim * (sx < 0 ? 1.0 : 0.6));
        part(c, length(g - float2(0.097, 0.213)) - 0.034, float2(sx * (m - 0.097), b.y - 0.213) / 0.034, steel);
        part(c, box(g, float2(0.098, 0.214), float2(0.028, 0.025), 0.014), float2(sx * (m - 0.098) / 0.028, (b.y - 0.214) / 0.025), trim);
        part(c, box(b, float2(0, 0.320), float2(0.070, 0.028), 0.016), float2(b.x / 0.070, (b.y - 0.320) / 0.028), steel);
        part(c, length(g - float2(0.074, 0.312)) - 0.028, float2(sx * (m - 0.074), b.y - 0.312) / 0.028, shell * 0.8);
        fill(c, length(g - float2(0.074, 0.312)) - 0.008, steel * 0.7);
        part(c, box(b, float2(0, 0.385), float2(0.066, 0.052), 0.016), float2(b.x / 0.066, (b.y - 0.385) / 0.09), steel);   // waist
        [unroll] for (int r = 0; r < 3; r++) fill(c, box(b, float2(0, 0.365 + 0.022 * r), float2(0.056, 0.004), 0.003), steel * (b.x < 0 ? 1.7 : 1.2));
        // arms: the left one hangs, the right one reaches out and holds the signal staff
        float raise = b.x > 0 ? 1 : 0;
        float2 el = lerp(float2(0.218, 0.400), float2(0.210, 0.392), raise), hd = lerp(float2(0.214, 0.250), float2(0.262, 0.452), raise);
        limb(c, g, float2(0.180, 0.55), el, 0.028, sx, steel);
        limb(c, g, el, lerp(el, hd, 0.88), 0.033, sx, shell);
        part(c, length(g - el) - 0.031, float2(sx * (m - el.x), b.y - el.y) / 0.031, trim);
        // staff
        float2 st = float2(q.x - 0.268, q.y);
        part(c, max(abs(st.x) - 0.0070, st.y - 0.80), float2(st.x / 0.007, 0), float3(0.50, 0.40, 0.58));
        [branch] if (b.x > 0) {                                    // palm behind, fingers wrapped round the front
            float2 k = b - float2(0.268, 0.452);
            part(c, box(k, float2(-0.020, 0), float2(0.019, 0.036), 0.012), float2((k.x + 0.012) / 0.034, k.y / 0.04), steel * 1.15);
            float fy = k.y - 0.018 * clamp(round(k.y / 0.018), -1.0, 1.0);
            part(c, box(float2(k.x, fy), float2(-0.001, 0), float2(0.021, 0.0082), 0.0075), float2(k.x / 0.03, fy / 0.012), shell * 0.95);
            part(c, line_(k, float2(-0.022, 0.030), float2(0.004, 0.041), 0.0085), float2(k.x / 0.03, 0), shell * 0.95);
        } else {
            part(c, box(g, hd, float2(0.031, 0.030), 0.014), float2(sx * (m - hd.x), b.y - hd.y) / 0.032, steel * 1.15);
            fill(c, box(g, hd - float2(0, 0.016), float2(0.0014, 0.015), 0), steel * 0.5);
        }
        // chest
        float cw = 0.150 - (0.60 - b.y) * 0.35;
        float chest = box(b, float2(0, 0.510), float2(cw, 0.095), 0.030);
        float2 uc = float2(b.x / cw, (b.y - 0.510) / 0.095);
        part(c, chest, uc, shell);
        float shade = lerp(1.06, 0.60, smoothstep(-0.07, 0.11, uc.x + 0.32 * uc.y * uc.y - 0.16 * uc.y - 0.14));
        fill(c, max(chest + 0.002, abs(b.y - 0.455 - m * 0.35) - 0.011), trim * shade);
        fill(c, max(chest + 0.012, abs(m - 0.082) - 0.0014), shell * 0.6 * shade);
        inked(c, length(b - float2(0, 0.535)) - 0.034, steel);
        fill(c, length(b - float2(0, 0.535)) - 0.025, lerp(float3(0.80, 0.36, 0.20), lamp, wake));
        float pen;                                                 // its badge: S for SAGE
        fill(c, s_line(float2(b.x, 0.535 - b.y), 0.0076, pen) - 0.0034, float3(0.30, 0.14, 0.24));
        // shoulders like upturned bowls
        float2 s = g - float2(0.198, 0.575);
        float bowl = max(length(s * float2(0.92, 1)) - 0.078, -s.y - 0.026);
        float2 us = float2(sx * s.x, s.y - 0.012) / 0.072;
        part(c, bowl, us, shell);
        fill(c, max(bowl + 0.001, abs(s.y + 0.012) - 0.007), trim * (us.x > 0.15 ? 0.65 : 1.05));
        fill(c, length(s - float2(0.004, 0.028)) - 0.009, steel);
        // head
        float turn = 0.012 * sin(time * 0.21);
        part(c, box(b, float2(0, 0.622), float2(0.030, 0.022), 0.006), float2(b.x / 0.03, 0), steel);
        float2 h = b - float2(0, 0.690);
        float head = max(length(h * float2(1.0, 1.12)) - 0.066, -h.y - 0.044);
        part(c, head, h / 0.064, shell);
        fill(c, max(head, abs(h.x - turn) - 0.007 + (h.y < 0.026 ? 1 : 0)), trim);
        // every so often the eyes close, and a message runs through the visor like news on a screen
        const float EVERY = 32, LIGHT = 0.0034, SPEED = 24;        // seconds, size of a light, lights a second
        float at = time - EVERY * floor(time / EVERY) - 12;
        int story = (int)fmod(floor(time / EVERY), NEWS_COUNT), from = NEWS_AT[story], count = NEWS_AT[story + 1] - from;
        float open_ = smoothstep(-0.7, -0.1, at) * smoothstep(0.7, 0.1, at - (count * 6 + 38) / SPEED);
        float blink = 1 - smoothstep(0.10, 0.03, abs(frac(time / 5.3) * 5.3 - 2.6));
        float band = max(head + 0.006, abs(h.y - 0.002) - 0.0135 - 0.0025 * open_);
        fill(c, band, float3(0.07, 0.06, 0.16));
        float2 eye = float2(abs(h.x - turn * 1.6) - 0.023, h.y - 0.002);
        float lid = abs(eye.y) + 0.002 - 0.0105 * blink * (1 - open_);
        fill(c, max(max(band, lid), length(eye * float2(0.72, 1)) - 0.0085), lerp(float3(0.9, 0.5, 0.2), float3(1.0, 0.92, 0.62), wake));
        [branch] if (open_ > 0.99 && band < 0) {
            float on = news_at(from, count, float2((h.x - 0.062) / LIGHT + at * SPEED, (0.002 - h.y) / LIGHT + 3.5));
            c = lerp(c, float3(1.0, 0.86, 0.46), smoothstep(0.25, 0.70, on) * smoothstep(0, -0.004, band));
        }
        c += lamp * 0.40 * wake * ((1 - 0.8 * open_) * exp(-dot(eye, eye) * 1600) + 0.8 * exp(-dot(b - float2(0, 0.535), b - float2(0, 0.535)) * 500));
        // the lantern on top of the staff
        inked(c, box(st, float2(0, 0.815), float2(0.020, 0.024), 0.008), float3(0.32, 0.29, 0.46));
        fill(c, box(st, float2(0, 0.815), float2(0.012, 0.015), 0.005), float3(1.0, 0.94, 0.72));
    }
    float2 v2 = p - top;
    c += float3(1.0, 0.76, 0.42) * 0.5 * exp(-dot(v2, v2) * 420);
    // foam where the legs and staff stand in the water, and the chest lamp's reflection
    [branch] if (p.y > wl - 0.012) {
        float lap = 0.0025 * sin(p.x * 260 + time * 2.0);
        float2 f = float2(abs(q.x) - 0.099, (p.y - wl + lap) * 6);
        float ring = min(abs(length(f) - 0.064) - 0.006, abs(length(float2(q.x - 0.268, f.y)) - 0.016) - 0.004);
        fill(c, ring, float3(0.98, 0.76, 0.70));
        c += lamp * 0.35 * wake * exp(-q.x * q.x * 1500) * smoothstep(0.5, 0.8, noise(float2(p.x * 40, p.y * 300 - time * 0.9)));
    }
    // small patrol ships circling it, each drawing a trail of light
    [unroll] for (int n = 0; n < 4; n++) {
        float t = time * (0.10 + 0.02 * n) + n * 1.7;
        float2 o = p - float2(cx - 0.12 + (0.46 + 0.07 * n) * cos(t), 0.30 + 0.065 * n + 0.04 * sin(t * 2.0));
        float way = sin(t) > 0 ? -1 : 1; o.x *= way;
        [branch] if (abs(o.y) < 0.035 && o.x > -0.19 && o.x < 0.05) {
            float speed = saturate(abs(sin(t)) * 2.5);
            float back = saturate((-o.x - 0.022) / 0.15);
            float ty = o.y + way * cos(t * 2.0) * 0.03 * back;
            c += float3(0.55, 0.90, 1.0) * step(o.x, -0.022) * (1 - back) * (1 - back) * exp(-ty * ty * 9e4) * 0.85 * speed;
            o.x /= 0.45 + 0.55 * speed;                            // foreshortened as it turns
            float fin = max(max(-o.y - 0.016, o.y), max(-0.022 - o.x, o.x + 0.006 + o.y * 1.1));
            inked(c, fin, float3(0.30, 0.66, 0.68));
            float hull = max(length(o * float2(0.40, 1)) - 0.0100, o.y - 0.0065);
            inked(c, hull, o.y > 0.0015 ? float3(0.40, 0.32, 0.55) : float3(0.93, 0.82, 0.83));
            fill(c, length((o - float2(0.008, -0.0055)) * float2(0.6, 1)) - 0.0048, float3(0.14, 0.20, 0.40));
            fill(c, box(o, float2(-0.004, 0.0015), float2(0.013, 0.0012), 0), float3(1.0, 0.55, 0.35));
            float2 e = o - float2(-0.026, 0);
            c += float3(0.45, 0.88, 1.0) * exp(-dot(e, e) * 3e4) * 0.9;
        }
    }
    // an elevated train over the water, and the near waterfront
    float3 iron = float3(0.17, 0.11, 0.28);
    fill(c, max(abs(frac(p.x / 0.16) - 0.5) * 0.16 - 0.0045, abs(p.y - 0.945) - 0.058), iron);
    fill(c, abs(p.y - 0.887) - 0.0048, iron);
    float tr = p.x - (frac(time / 26) * (asp + 1.4) - 0.7);
    float car = max(abs(tr) - 0.30, abs(p.y - 0.8695) - 0.0125);
    fill(c, max(car - 0.0025, -1.0), iron);
    fill(c, max(car, 0.0016 - abs(frac(tr / 0.10) - 0.5) * 0.10 + (abs(tr) > 0.29 ? -1 : 0)), float3(0.86, 0.72, 0.76));
    fill(c, max(max(car, abs(p.y - 0.867) - 0.0048), abs(frac(tr / 0.020) - 0.5) * 0.020 - 0.0065), float3(1.0, 0.86, 0.50));
    [branch] if (p.y > 0.88) towers(c, p + float2(0.04, 0), 1.025, 0.092, 0.125, 15, float3(0.12, 0.085, 0.22), 1.0);
    return finish(c, pos.xy);
}

// ---- sky isles: airships between floating islands ----

// A tree standing at o = 0, about 2.6 s tall. kind: 0 broadleaf, 1 fir, 2 poplar, 3 bush.
void isle_tree(inout float3 c, float2 o, float s, int kind, float seed, float haze) {
    [branch] if (abs(o.x) > s * 1.5 || o.y > s * 3.6 || o.y < -s * 0.2) return;
    float3 air = float3(0.62, 0.82, 0.97), bark = float3(0.45, 0.30, 0.26);
    float ragged = s * 0.22 * (noise(o * 5 / s + seed) - 0.5);
    float leaf, lit;
    float3 dark, light;
    if (kind == 1) {
        fill(c, line_(o, 0, float2(0, s * 0.8), s * 0.11), lerp(bark, air, haze));
        float v = saturate((s * 3.3 - o.y) / (s * 2.8)), tier = frac(v * 3.0 - 0.02);
        leaf = max(abs(o.x) - s * (0.12 + 0.75 * v) * (0.55 + 0.45 * tier), max(o.y - s * 3.3, s * 0.5 - o.y)) + ragged * 0.4;
        lit = step(0, o.x);
        dark = float3(0.13, 0.42, 0.38); light = float3(0.27, 0.62, 0.42);
    } else if (kind == 2) {
        fill(c, line_(o, 0, float2(0, s * 1.0), s * 0.10), lerp(bark, air, haze));
        float2 e = o - float2(0, s * 1.9);
        leaf = (length(e / float2(0.50, 1.35)) - s) * 0.55 + ragged;
        lit = step(0, e.x - e.y * 0.22);
        dark = float3(0.36, 0.60, 0.28); light = float3(0.70, 0.84, 0.34);
    } else if (kind == 3) {
        leaf = min(length(o - float2(-s * 0.45, s * 0.35)) - s * 0.55, length(o - float2(s * 0.30, s * 0.45)) - s * 0.70);
        leaf = max(leaf, -o.y) + ragged;
        lit = step(s * 0.62, o.y + o.x * 0.4);
        dark = float3(0.24, 0.55, 0.34); light = float3(0.50, 0.77, 0.36);
    } else {
        fill(c, line_(o, 0, float2(0, s * 1.3), s * 0.13), lerp(bark, air, haze));
        fill(c, line_(o, float2(0, s * 0.7), float2(-s * 0.4, s * 1.3), s * 0.06), lerp(bark, air, haze));
        float2 a = o - float2(-s * 0.55, s * 1.50), b = o - float2(s * 0.10, s * 2.10), d = o - float2(s * 0.65, s * 1.55);
        float la = length(a) - s * 0.62, lb = length(b) - s * 0.80, ld = length(d) - s * 0.58;
        leaf = min(la, min(lb, ld)) + ragged;
        lit = step(min(length(a - s * float2(0.16, 0.22)) - s * 0.42, min(length(b - s * float2(0.2, 0.22)) - s * 0.58, length(d - s * float2(0.14, 0.2)) - s * 0.36)), 0);
        dark = float3(0.22, 0.56, 0.37); light = float3(0.55, 0.81, 0.36);
    }
    fill(c, leaf, lerp(lit > 0.5 ? light : dark, air, haze));
}

// One rocky point under an island: top half width hw, reaching down by depth.
float crag(float2 q, float off, float hw, float depth, float bend, float power) {
    float t = saturate(-q.y / depth);
    float step_ = 0.10 * step(frac(t * 3.4 + off * 31), 0.40) * (1 - t);
    return max(abs(q.x - off - bend * t) - hw * (1 - pow(t, power) + step_), max(q.y, -q.y - depth));
}

// q: from the middle of the grass, y up; w: half width.
void isle(inout float3 c, float2 q, float w, float seed, float haze) {
    float3 air = float3(0.62, 0.82, 0.97);
    [branch] if (abs(q.x) > w * 1.5 || q.y > w * 1.3 || q.y < -w * 1.75) return;
    float r1 = hash(float2(seed, 1.7)), r2 = hash(float2(seed, 8.3)), side = r1 > 0.5 ? 1 : -1;
    float depth = w * (0.95 + 0.35 * r2);
    // roots, behind the rock so they only show where they leave it
    [unroll] for (int j = 0; j < 4; j++) {
        float r = hash(float2(j + 3, seed)), x0 = w * (-0.72 + 0.46 * j + 0.20 * (r - 0.5));
        float top = -depth * 0.25 * (1.2 - abs(x0) / w), len = w * (0.30 + 0.42 * r) + depth * 0.18;
        float k = (top - q.y) / len;
        [branch] if (k > 0 && k < 1) {
            float d = abs(q.x - x0 - w * 0.045 * sin(k * 9 + j * 2 + seed) * k) - w * 0.012 * (1 - k * 0.8);
            fill(c, d, lerp(float3(0.36, 0.30, 0.30), air, haze));
        }
    }
    [branch] if (q.y < w * 0.08 && q.y > -depth - w * 0.08) {
    float rock = crag(q, -side * w * 0.08, w * 0.86, depth, side * w * (0.10 + 0.30 * r2), 0.55 + 0.35 * r1);
    rock = min(rock, crag(q, side * w * 0.50, w * 0.46, depth * (0.55 + 0.30 * r1), side * w * 0.12, 1.1));
    rock = min(rock, crag(q, -side * w * 0.62, w * 0.33, depth * (0.30 + 0.25 * r2), -side * w * 0.05, 0.9));
    rock += 0.09 * w * (noise(q * 14 / w + seed) - 0.5);
    float facet = noise(float2(q.x * 7 / w + q.y * 4 / w, q.y * 2.2 / w + seed));
    float3 stone = facet > 0.55 ? float3(0.80, 0.68, 0.62) : facet > 0.36 ? float3(0.62, 0.51, 0.54) : float3(0.45, 0.38, 0.50);
    stone = lerp(stone, float3(0.42, 0.44, 0.66), saturate(-q.y / depth) * 0.55);
    fill(c, rock, lerp(stone, air, haze));
    }
    // a mossy outcrop on the flank
    float2 g = q - float2(side * w * (0.80 - 0.22 * r2), -depth * (0.26 + 0.10 * r2));
    [branch] if (abs(g.x) < w * 0.35 && g.y > -w * 0.4 && g.y < w * 0.25) {
        float shelf = max(abs(g.x) * 0.9 + max(0, -g.y) * 0.8 - w * 0.19, g.y) + w * 0.05 * (noise(g * 22 / w) - 0.5);
        fill(c, shelf, lerp(g.y > -w * 0.040 ? float3(0.52, 0.78, 0.36) : g.x * side > 0 ? float3(0.68, 0.56, 0.58) : float3(0.55, 0.45, 0.54), air, haze));
        isle_tree(c, g - float2(side * w * 0.07, -w * 0.008), w * 0.052, 1, seed, haze);
    }
    // small rocks adrift beside the island
    [unroll] for (int m = 0; m < 3; m++) {
        float r = hash(float2(m + 11, seed)), sm = m == 2 ? -side : (m ? side : -side), rad = w * (0.12 - 0.030 * m);
        float2 u = q - float2(sm * w * (1.20 + 0.10 * r - 0.05 * m), -w * (0.22 + 0.40 * m * r2 + 0.20 * m) + w * 0.035 * sin(time * 0.6 + m * 2.4 + seed));
        [branch] if (abs(u.x) < rad * 1.3 && abs(u.y) < rad * 1.8) {
            float d = max(abs(u.x) * 0.85 + max(0, -u.y) * (0.6 + 0.3 * r) - rad, u.y - rad * 0.25) + rad * 0.35 * (noise(u * 3 / rad + seed + m) - 0.5);
            float3 col = u.y > rad * 0.0 ? float3(0.52, 0.78, 0.36) : u.x > 0 ? float3(0.68, 0.56, 0.58) : float3(0.47, 0.40, 0.52);
            fill(c, d, lerp(col, air, haze));
        }
    }
    // trees stand behind the front edge of the turf
    if (seed == 12) {                                              // the home island keeps room for the mill and house
        isle_tree(c, q - float2(-0.255, 0), 0.027, 1, 2, haze);
        isle_tree(c, q - float2(-0.180, 0), 0.047, 0, 4, haze);
        isle_tree(c, q - float2(-0.092, 0), 0.040, 2, 5, haze);
        isle_tree(c, q - float2(-0.128, 0), 0.022, 3, 6, haze);
        isle_tree(c, q - float2(-0.040, 0), 0.025, 1, 7, haze);
        isle_tree(c, q - float2(0.262, 0), 0.020, 3, 8, haze);
    } else {
        [unroll] for (int k = 0; k < 4; k++) {
            float r = hash(float2(k, seed)), r3 = hash(float2(k + 20, seed));
            float x = w * (-0.68 + 0.42 * k + 0.30 * (r3 - 0.5)), s = w * (0.075 + 0.11 * r * r + (k == (int)(r2 * 3.9) ? 0.045 : 0));
            isle_tree(c, q - float2(x, 0), s, (int)fmod(k + floor(r1 * 4) + (r3 > 0.75 ? 2 : 0), 4), seed + k, haze);
        }
    }
    float hang = w * (0.07 + 0.13 * noise(float2(q.x * 22 / w, seed)));
    float grass = max(abs(q.x) - w * 1.02 + max(0, -q.y) * 0.8, max(q.y - w * 0.035 * noise(float2(q.x * 12 / w, seed + 2)), -q.y - hang));
    fill(c, grass, lerp(q.y > -w * 0.045 ? float3(0.60, 0.86, 0.36) : float3(0.30, 0.66, 0.36), air, haze));
}

// q: from the lip, y up; w: half width at the lip; out_: which way it arcs.
void falls(inout float3 c, float2 q, float w, float len, float out_) {
    [branch] if (q.y > 0.012 || q.y < -len - 0.07 || abs(q.x) > 0.11) return;
    float t = saturate(-q.y / len), x = q.x - out_ * 0.016 * sqrt(t), wide = w * (1 + 0.9 * t);
    if (q.y <= 0) {
        float s = noise(float2(x / wide * 3.2 + 7, q.y * 14 + time * 2.2));
        float3 water = lerp(float3(0.30, 0.66, 0.95), float3(1, 1, 1), smoothstep(0.30, 0.68, s));
        water = lerp(water, float3(0.22, 0.52, 0.86), smoothstep(0.55, 0.95, abs(x) / wide) * 0.8);
        c = lerp(c, water, smoothstep(wide + px(), wide - px(), abs(x)) * smoothstep(1.0, 0.65, t));
    }
    float2 lip = float2(q.x / (w * 1.7), (q.y + 0.002) / 0.006);  // foam where it spills over the turf
    c = lerp(c, float3(0.95, 0.99, 1), smoothstep(1.1, 0.8, length(lip)));
    float2 foot = float2(x, q.y + len * 0.93);                    // mist where it breaks up
    [branch] if (abs(foot.y) < 0.08) {
        float n = noise(float2(foot.x * 55, foot.y * 55 + time * 0.7));
        float d = length(foot * float2(0.75, 1.5)) / (w * 3.4) + (n - 0.5) * 0.9;
        c = lerp(c, lerp(float3(0.80, 0.90, 1.0), float3(1, 1, 1), n), smoothstep(1.15, 0.15, d) * 0.92);
    }
}

// A small heap of cloud with a flat, soft base. q: from the middle of the base, y up.
void heap(inout float3 c, float2 q, float s, float alpha, float3 lit, float3 shaded) {
    q /= s;
    [branch] if (abs(q.x) > 2.3 || q.y > 1.7 || q.y < -0.1) return;
    float d = 9, top = 9;
    const float3 puff[5] = { float3(-1.35, 0.05, 0.55), float3(-0.60, 0.30, 0.75), float3(0.20, 0.55, 0.92), float3(0.95, 0.25, 0.68), float3(1.60, 0.02, 0.48) };
    [unroll] for (int i = 0; i < 5; i++) {
        d = min(d, length(q - puff[i].xy) - puff[i].z);
        top = min(top, length(q - puff[i].xy - float2(0.14, 0.17) * puff[i].z) - puff[i].z * 0.80);
    }
    float n = noise(q * 3.5 + s * 90) - 0.5;
    d += 0.22 * n; top += 0.30 * n;
    float3 col = lerp(shaded, lit, smoothstep(0.22, -0.10, top));
    float e = px() / s;
    c = lerp(c, col, smoothstep(e, -e, d) * smoothstep(0.0, 0.55, q.y) * alpha);
}

// An ellipse with an even outline all the way round.
float oval(float2 p, float2 r) {
    float k0 = length(p / r), k1 = length(p / (r * r));
    return k0 * (k0 - 1) / max(k1, 0.0001);
}

void airship(inout float3 c, float2 q, float s, float3 hull, float3 stripe, float haze) {
    q /= s;
    [branch] if (abs(q.x) > 0.27 || abs(q.y) > 0.16) return;
    float3 air = float3(0.62, 0.82, 0.97);
    float aa = px() / s;
    float3 ink = lerp(float3(0.05, 0.05, 0.07), air, haze * 0.6);
    // swept tail fins, above and below
    float2 f = float2(q.x, abs(q.y - 0.030));
    float fin = max(max(dot(f - float2(-0.100, 0.030), float2(0.62, 0.785)), f.y - 0.084), -f.x - 0.205 + (0.084 - f.y) * 0.12);
    fin = max(fin, max(f.x + 0.09, 0.012 - f.y)) - 0.004;
    fill(c, (fin - 0.0030 / s), ink);
    fill(c, fin, lerp(q.y > 0.030 ? stripe : stripe * 0.82, air, haze));
    fill(c, max(fin + 0.006, abs(f.x + 0.176 + (f.y - 0.05) * 0.5) - 0.004), lerp(float3(1.0, 0.95, 0.85), air, haze));
    // rigging down to the gondola
    [unroll] for (int k = 0; k < 4; k++) {
        float x1 = -0.090 + 0.060 * k, x2 = -0.045 + 0.030 * k;
        fill(c, line_(q, float2(x1, -0.022), float2(x2, -0.064), 0.0014), lerp(float3(0.22, 0.17, 0.22), air, haze));
    }
    float2 e = q - float2(0, 0.030), ab = float2(0.180, 0.066);
    float bag = oval(e, ab);
    fill(c, bag - 0.0030 / s, ink);
    float2 n = e / ab;
    float3 skin = n.y > 0.27 ? hull : n.y > -0.36 ? hull * 0.91 : hull * float3(0.72, 0.72, 0.82);
    float round_ = sqrt(max(0.001, 1 - n.y * n.y)), u = n.x / round_;
    float rib = abs(u - floor(u * 3 + 0.5) / 3) * ab.x * round_;
    skin *= 1 - 0.20 * smoothstep(0.0016 + aa, 0.0016 - aa, rib) * step(abs(u), 0.85);
    skin *= 1 - 0.15 * smoothstep(0.0014 + aa, 0.0014 - aa, abs(e.y - 0.034 * sqrt(max(0, 1 - n.x * n.x))));
    skin = lerp(skin, stripe, smoothstep(aa, -aa, abs(e.y + 0.010 + e.x * e.x * 0.30) - 0.0085));
    skin = lerp(skin, stripe, smoothstep(aa, -aa, 0.158 - e.x));                       // nose cap
    skin = lerp(skin, 1, 0.55 * smoothstep(1.0, 0.4, length((e - float2(0.045, 0.038)) / float2(0.070, 0.012))));
    fill(c, bag, lerp(skin, air, haze));
    // the side tail plane
    float plane_ = max(abs(e.y + 0.001 + 0.0) - 0.004 - max(0, -e.x - 0.11) * 0.16, max(e.x + 0.105, -e.x - 0.200));
    fill(c, plane_ - 0.0026 / s, ink);
    fill(c, plane_, lerp(stripe * 0.9, air, haze));
    // gondola, with the engine and propeller on its stern
    fill(c, line_(q, float2(-0.052, -0.071), float2(-0.080, -0.071), 0.0042), lerp(float3(0.30, 0.24, 0.30), air, haze));
    float car = box(q, float2(0.002, -0.072), float2(0.058 + (q.y + 0.072) * 0.35, 0.016), 0.009);
    fill(c, car - 0.0028 / s, ink);
    fill(c, car, lerp(q.y > -0.062 ? float3(0.80, 0.54, 0.34) : float3(0.62, 0.38, 0.26), air, haze));
    fill(c, max(car + 0.004, max(abs(q.y + 0.070) - 0.0052, abs(frac(q.x / 0.019 + 0.5) - 0.5) * 0.019 - 0.0058)), lerp(float3(1.0, 0.90, 0.60), air, haze));
    float2 pr = q - float2(-0.083, -0.071);
    fill(c, oval(pr, float2(0.0050, 0.027)), lerp(c, float3(0.93, 0.95, 1), 0.45));
    float blade = 0.027 * abs(cos(time * 11));
    fill(c, oval(float2(pr.x, abs(pr.y) - blade * 0.5), float2(0.0042, blade * 0.5 + 0.0025)), lerp(float3(0.30, 0.24, 0.30), air, haze));
    fill(c, length(pr) - 0.0058, lerp(stripe, air, haze));
}

float4 skyisles(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy / res.y;
    float asp = res.x / res.y;
    float3 c = lerp(float3(0.10, 0.38, 0.82), float3(0.74, 0.91, 0.99), smoothstep(-0.05, 0.95, p.y));
    float2 sun = p - float2(asp * 0.90, 0.06);
    c += float3(0.60, 0.52, 0.34) * exp(-dot(sun, sun) * 5);
    cumulus(c, p, p.x + time * 0.0016, 0.80, 1.15, 31, float3(1, 1, 1), float3(0.62, 0.78, 0.95));
    // clouds in the middle sky, kept low so the clock stays clear
    float tower = frac(0.46 - time * 0.0005) * (asp + 1.0) - 0.5;
    heap(c, float2(p.x - tower, 0.780 - p.y), 0.165, 0.80, float3(0.97, 0.98, 1), float3(0.66, 0.80, 0.96));
    [unroll] for (int n = 0; n < 3; n++) {
        float x = frac(0.08 + n * 0.36 - time * (0.0012 + 0.0003 * n)) * (asp + 0.6) - 0.3;
        heap(c, float2(p.x - x, 0.455 + 0.045 * (n == 1) - 0.030 * (n == 2) - p.y), 0.052 + 0.014 * (n == 1), 0.88, float3(1, 1, 1), float3(0.68, 0.81, 0.97));
    }
    // far islands
    [unroll] for (int k = 0; k < 3; k++) {
        float x = frac(0.12 + k * 0.37 - time * 0.0007) * (asp + 0.4) - 0.2;
        isle(c, float2(p.x - x, 0.45 + 0.055 * k * (k == 1 ? -1.6 : 1) + 0.006 * sin(time * 0.4 + k * 2) - p.y), 0.070 + 0.018 * k, 40 + k * 7, 0.52);
    }
    float a1 = frac(time / 150 + 0.30) * (asp + 0.6) - 0.3;
    airship(c, float2(p.x - a1, 0.340 + 0.008 * sin(time * 0.5) - p.y), 0.52, float3(0.98, 0.86, 0.60), float3(0.35, 0.50, 0.78), 0.30);
    cumulus(c, p, p.x + time * 0.0040 + 9, 0.94, 0.72, 47, float3(1, 1, 1), float3(0.70, 0.83, 0.97));
    // a middle island with a waterfall
    float2 m = float2(p.x - asp * 0.25, 0.600 + 0.007 * sin(time * 0.45) - p.y);
    isle(c, m, 0.150, 5, 0.12);
    falls(c, m - float2(0.108, -0.002), 0.010, 0.36, 1);
    // the home island: windmill, cottage and two waterfalls
    float2 h = float2(p.x - asp * 0.70, 0.560 + 0.009 * sin(time * 0.35 + 1) - p.y);
    isle(c, h, 0.290, 12, 0);
    // weathered into the rock of the home island
    float2 rock_ = float2(h.x + 0.045, -h.y);
    float cutd = name_at(rock_, float2(0, 0.066), 0.034, 0.30) + 0.0035 * (noise(h * 120) - 0.4);
    float lip = name_at(rock_ - float2(0.0012, 0.0022), float2(0, 0.066), 0.034, 0.30) + 0.0035 * (noise(h * 120) - 0.4);
    c = lerp(c, c * 1.12, ink_(lip) * 0.8);
    c = lerp(c, c * float3(0.80, 0.80, 0.86), ink_(cutd));
    falls(c, h - float2(-0.222, -0.002), 0.015, 0.40, -1);
    falls(c, h - float2(0.128, -0.002), 0.012, 0.37, 1);
    float2 o = h - float2(0.070, 0.002);                           // windmill
    float mill = max(abs(o.x) - 0.036 + o.y * 0.095, max(-o.y, o.y - 0.165));
    inked(c, mill, o.x > 0.004 ? float3(1.0, 0.97, 0.90) : float3(0.84, 0.82, 0.88));
    inked(c, max(abs(o.x) * 0.9 + (o.y - 0.165) * 0.75 - 0.026, 0.163 - o.y), float3(0.90, 0.42, 0.34));
    fill(c, box(o, float2(0, 0.018), float2(0.009, 0.019), 0.008), float3(0.50, 0.30, 0.24));
    fill(c, length(o - float2(0.002, 0.095)) - 0.0085, float3(0.36, 0.55, 0.72));
    float2 v = o - float2(0, 0.158);
    float an = time * 0.5, ca = cos(an), sa = sin(an);
    v = float2(ca * v.x + sa * v.y, ca * v.y - sa * v.x);
    v = abs(v.x) > abs(v.y) ? float2(v.x, v.y) * (v.x > 0 ? 1 : -1) : float2(v.y, -v.x) * (v.y > 0 ? 1 : -1);
    inked(c, box(v, float2(0.062, 0.0085), float2(0.045, 0.0085), 0.001), frac(v.x * 90) < 0.2 ? float3(0.80, 0.70, 0.58) : float3(1.0, 0.96, 0.86));
    fill(c, line_(v, 0, float2(0.108, 0), 0.0018), float3(0.45, 0.30, 0.24));
    fill(c, length(v) - 0.006, float3(0.45, 0.30, 0.24));
    float2 t = h - float2(0.190, 0.002);                           // cottage
    inked(c, box(t, float2(0, 0.026), float2(0.036, 0.028), 0.002), float3(1.0, 0.94, 0.82));
    inked(c, max(abs(t.x) * 0.62 + (t.y - 0.052) * 0.85 - 0.031, 0.050 - t.y), float3(0.30, 0.52, 0.74));
    fill(c, box(t, float2(-0.014, 0.018), float2(0.008, 0.019), 0.002), float3(0.55, 0.33, 0.25));
    fill(c, box(t, float2(0.015, 0.028), float2(0.008, 0.008), 0.001), float3(0.98, 0.80, 0.42));
    [unroll] for (int s = 0; s < 3; s++) {                         // chimney smoke
        float z = frac(time * 0.12 + s / 3.0);
        c = lerp(c, 1, 0.75 * (1 - z) * smoothstep(0.004, -0.004, length(t - float2(0.022 + 0.05 * z * z + 0.006 * sin(z * 9), 0.088 + 0.10 * z)) - 0.006 - 0.014 * z));
    }
    // the big airship passes in front
    float a2 = asp + 0.45 - frac(time / 95 + 0.62) * (asp + 0.9);
    airship(c, float2(a2 - p.x, 0.385 + 0.012 * sin(time * 0.4 + 2) - p.y), 1.10, float3(1.0, 0.97, 0.90), float3(0.93, 0.44, 0.36), 0);
    // birds
    [unroll] for (int b = 0; b < 5; b++) {
        float2 g = p - float2(frac(time * 0.011 + 0.45) * (asp + 0.4) - 0.2 - 0.030 * abs(b - 2), 0.47 + 0.02 * (b - 2) + 0.004 * sin(time + b));
        g.x = abs(g.x);
        fill(c, line_(g, 0, float2(0.011, -0.0065 * sin(time * 6 + b * 1.3)), 0.0014), float3(0.20, 0.30, 0.48));
    }
    cumulus(c, p, p.x + time * 0.0100 + 20, 1.12, 0.62, 61, float3(1, 1, 1), float3(0.80, 0.89, 0.99));
    return finish(c, pos.xy);
}

// ---- night train ----

float3 train_view(float2 p, float asp, out float glow) {
    float aa = px();
    glow = 0;
    float3 c = lerp(float3(0.030, 0.040, 0.130), float3(0.29, 0.22, 0.44), smoothstep(0, 0.62, p.y));
    c = lerp(c, float3(0.86, 0.48, 0.46), smoothstep(0.40, 0.72, p.y) * 0.62);
    c += stars(p) * smoothstep(0.55, 0.15, p.y);
    float2 m = p - float2(asp * 0.24, 0.20);
    float md = length(m);
    c += float3(0.90, 0.82, 0.70) * exp(-md * 9) * 0.35;
    fill(c, max(md - 0.055, 0.050 - length(m - float2(0.024, -0.012))), float3(1.0, 0.95, 0.82));
    c = lerp(c, float3(0.33, 0.25, 0.46), smoothstep(-aa, aa, p.y - 0.60 + 0.26 * fbm(float2(p.x * 1.7 + 5, 3))));
    c = lerp(c, float3(0.21, 0.17, 0.37), smoothstep(-aa, aa, p.y - 0.675 + 0.22 * fbm(float2(p.x * 2.5 + 21, 6))));
    c = lerp(c, float3(0.135, 0.12, 0.28), pines(p, 0.70 + 0.012 * sin(p.x * 6), 30, 0.075, 3));
    // viaduct
    const float DECK = 0.640;
    float ax = frac(p.x * 6.2) - 0.5;
    float arch = 0.36 - length(float2(ax, max(0, 0.735 - p.y) * 6.2));
    float stone = max(DECK - p.y, arch);
    float3 sc = lerp(float3(0.150, 0.125, 0.255), float3(0.095, 0.085, 0.200), smoothstep(DECK, 0.80, p.y));
    sc *= 0.92 + 0.10 * step(0.12, frac(p.y * 70)) * step(0.06, frac(p.x * 45 + 0.5 * floor(p.y * 70)));
    c = lerp(c, sc, smoothstep(aa, -aa, stone));
    // the train: x runs back from the nose of the engine
    float T = fmod(time, 46), nose = T * 0.115 - 0.25, x = nose - p.x, y = DECK - p.y;
    float car = floor((x - 0.215) / 0.185), cx = x - 0.215 - car * 0.185 - 0.0925;
    float3 lit = float3(1.0, 0.78, 0.40);
    if (car >= 0 && car < 6 && y > -0.01 && y < 0.09) {
        fill(c, box(float2(cx, y), float2(0, 0.040), float2(0.086, 0.027), 0.006), float3(0.46, 0.13, 0.20));
        fill(c, box(float2(cx, y), float2(0, 0.068), float2(0.089, 0.0055), 0.004), float3(0.20, 0.15, 0.28));
        fill(c, box(float2(cx, y), float2(0, 0.023), float2(0.086, 0.0022), 0), float3(0.90, 0.66, 0.34));
        float wx = (frac(cx / 0.0285 + 0.5) - 0.5) * 0.0285;
        float person = step(0.55, hash(float2(floor(cx / 0.0285 + 0.5), car + 3)));
        float win = box(float2(wx, y), float2(0, 0.046), float2(0.0094, 0.0115), 0.003);
        if (abs(cx) < 0.0712) {
            fill(c, win, lit);
            if (person > 0) fill(c, max(win, min(length(float2(wx, y - 0.046)) - 0.0042, length(float2(wx, y - 0.033)) - 0.0078)), float3(0.45, 0.22, 0.20));
        }
        fill(c, length(float2(abs(abs(cx) - 0.055) - 0.013, y - 0.008)) - 0.0082, float3(0.06, 0.05, 0.12));
    }
    if (x > -0.01 && x < 0.225 && y > -0.01 && y < 0.13) {
        float3 iron = float3(0.10, 0.11, 0.22);
        fill(c, box(float2(x, y), float2(0.074, 0.043), float2(0.066, 0.021), 0.018), iron + 0.05 * smoothstep(0.045, 0.062, y));
        fill(c, box(float2(x, y), float2(0.038, 0.076), float2(0.0085, 0.020), 0.001), iron);
        fill(c, box(float2(x, y), float2(0.038, 0.096), float2(0.0135, 0.0042), 0.002), float3(0.80, 0.55, 0.26));
        fill(c, length(float2(x, y) - float2(0.082, 0.066)) - 0.0105, float3(0.80, 0.55, 0.26));
        fill(c, box(float2(x, y), float2(0.158, 0.052), float2(0.029, 0.040), 0.003), float3(0.46, 0.13, 0.20));
        fill(c, box(float2(x, y), float2(0.158, 0.094), float2(0.036, 0.0048), 0.003), iron);
        fill(c, box(float2(x, y), float2(0.158, 0.066), float2(0.015, 0.014), 0.003), lit);
        fill(c, box(float2(x, y), float2(0.092, 0.020), float2(0.092, 0.0046), 0.002), float3(0.62, 0.17, 0.22));
        [unroll] for (int w = 0; w < 4; w++) {
            float2 q = float2(x, y) - float2(0.030 + w * 0.042 + 0.006 * (w > 0), w ? 0.0150 : 0.0095);
            float rr = w ? 0.0160 : 0.0100, an = atan2(q.y, q.x) + nose / 0.016;
            fill(c, length(q) - rr, float3(0.05, 0.05, 0.11));
            fill(c, max(length(q) - rr * 0.74, rr * 0.10 - abs(frac(an / 1.0472) - 0.5) * length(q)), float3(0.72, 0.24, 0.26));
        }
        fill(c, length(float2(x - 0.004, y - 0.050)) - 0.0065, float3(1.0, 0.95, 0.75));
    }
    float2 beam = float2(-x, y - 0.048);                           // headlamp
    if (beam.x > 0) c += float3(1.0, 0.85, 0.55) * exp(-beam.x * 5.5) * smoothstep(0.014 + beam.x * 0.26, 0, abs(beam.y + beam.x * 0.05)) * 0.36;
    if (x > 0.2 && x < 1.32) glow = exp(-abs(y - 0.045) * 26) * smoothstep(0.2, 0.3, x) * smoothstep(1.32, 1.2, x);
    c += float3(1.0, 0.60, 0.26) * glow * 0.12;
    // steam, left behind and thinning out
    float sx = x - 0.038;
    if (sx > -0.03 && sx < 0.9 && y > 0.09) {
        float rise = 0.112 + 0.115 * (1 - exp(-max(sx, 0) * 3.2)), spread = 0.012 + 0.075 * sqrt(max(sx, 0));
        float puff = fbm(float2(p.x * 13, p.y * 13 + time * 0.12));
        float dens = smoothstep(1.0, 0.15, abs(y - rise) / spread + (puff - 0.45) * 1.7) * exp(-max(sx, 0) * 2.6) * smoothstep(-0.02, 0.01, sx) * smoothstep(0.9, 0.5, sx);
        // now and then a puff leaves the chimney shaped like the next letter of the name, and is gone before the one after it
        float cells, tall_;
        apart.GetDimensions(cells, tall_);
        cells /= 160;
        float gap = min(2.2, 13.2 / max(cells, 1)), turn = floor((T - 4.4) / gap), age = (T - 4.4) / gap - turn;
        [branch] if (cells > 0 && turn >= 0 && turn < cells) {
            float gone = age * gap * 0.115, size = 0.024 + 0.042 * smoothstep(0, 0.75, age), loose = smoothstep(0.30, 0.95, age);
            float2 at = float2((4.4 + turn * gap) * 0.115 - 0.288 + gone * 0.10, DECK - 0.118 - 0.115 * (1 - exp(-gone * 3.2)));
            float2 curl = float2(fbm(p * 14 + float2(time * 0.10, 3)), fbm(p * 14 + float2(7, time * 0.12))) - 0.47;
            float2 u = (p - at + curl * (0.024 + 0.14 * loose)) / size * 64;
            [branch] if (abs(u.x) < 79 && abs(u.y) < 63) {
                float d = 1 - 2 * apart.SampleLevel(smooth_, float2((u.x + 80 + 160 * turn) / (160 * cells), u.y / 128 + 0.5), 0);
                float soft = 0.20 + 0.45 * loose, there = smoothstep(0.02, 0.30, age) * (1 - smoothstep(0.50, 0.95, age));
                float body = smoothstep(soft, -soft, d + (puff - 0.45) * 0.9), near_ = smoothstep(0.42, 0.0, d);
                dens = lerp(dens, dens * lerp(0.66, 1.08, body) + 0.13 * body, there * near_);
            }
        }
        c = lerp(c, lerp(float3(0.92, 0.80, 0.84), float3(0.50, 0.42, 0.62), saturate(0.75 - puff)), dens * 0.80);
    }
    return c;
}

float4 train(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy / res.y;
    float asp = res.x / res.y, glow;
    const float WATER = 0.800;
    float2 q = p;
    if (p.y > WATER) {
        float d = p.y - WATER;
        q.y = WATER - d * 1.25;
        q.x += (noise(float2(p.x * 7, d * 120 - time * 0.5)) - 0.5) * (0.008 + d * 0.12);
    }
    float3 c = train_view(q, asp, glow);
    if (p.y > WATER) {
        c = c * float3(0.60, 0.62, 0.80) + float3(0.015, 0.015, 0.045);
        c += smoothstep(0.74, 0.95, noise(float2(p.x * 10, (p.y - WATER) * 150 - time * 0.6))) * 0.05;
    }
    float shore = smoothstep(px() * 2, -px() * 2, abs(p.y - WATER) - 0.004);
    c = lerp(c, float3(0.07, 0.065, 0.16), shore);
    // reeds close by
    float gx = p.x * 46, id = floor(gx), r = hash(float2(id, 71)), edge = pow(abs(p.x / asp - 0.5) * 2, 2.5);
    float top = 1.03 - (0.05 + 0.17 * r) * edge, v = saturate((p.y - top) / 0.2);
    float bend = (r - 0.5) * 0.5 + 0.12 * sin(time * 0.6 + id * 0.4);
    float dx = abs(frac(gx) - 0.5 - bend * (1 - v) * (1 - v));
    if (p.y > top) c = lerp(c, float3(0.030, 0.028, 0.085), smoothstep(0.04, -0.04, dx - max(0.05 + v * 0.22, p.y < top + 0.03 ? 0.13 * step(0.6, r) : 0)));
    return finish(c, pos.xy);
}

// Blockbound. A 60-tile circuit, with a three-plane backdrop.
float bbFloor(float x) {
    float k=floor(frac(x/320)*4);
    return 136-16*min(k,4-k);
}
bool bbRect(float2 p,float x,float y,float w,float h) {
    p-=float2(x,y);
    return all(p>=0) && all(p<float2(w,h));
}
float3 bbColor(int n) {
    return float3((n>>16)&255,(n>>8)&255,n&255)/255.;
}
float4 blockbound(float4 pos:SV_Position):SV_Target {
    float2 p=floor((pos.xy-res*.5)*180/res.y)+float2(160,90);
    float t=fmod(time,40), a=t*.15707963, scroll=floor(t*24);
    float day=smoothstep(-.38,.38,cos(a)), dusk=1-smoothstep(0,.45,abs(cos(a)));
    float3 light=lerp(float3(.26,.34,.58),float3(1,1,1),day)+dusk*float3(.35,.04,0);
    float3 sky=lerp(bbColor(0x101637),bbColor(0x3895ec),day);
    float3 c=lerp(sky,lerp(lerp(bbColor(0x5261a7),bbColor(0xfff1bd),day),bbColor(0xff8056),dusk),saturate(p.y/103));
    float star=hash(p);
    if(star>.995) c+=(1-day)*(.55+.35*sin(a*40+star*9000));
    float2 sun=p-float2(224+52*sin(a),30+84*(1-abs(cos(a))));
    float3 glow=lerp(bbColor(0xaceaff),bbColor(0xffdc6c),day);
    c+=glow*.55*exp(-length(sun)*.052);
    if(max(abs(sun.x),abs(sun.y))<=10) c=lerp(bbColor(0xdcfbff),bbColor(0xffffcd),day);
    float2 cloud=floor((p+float2(t*4,0))/4);
    float cx=frac(cloud.x/40)*40;
    if(abs(cloud.y-11+floor(cx/20)*5)<floor(1+4*sin(cx*.15708)*sin(cx*.15708)) && frac(cx/20)<.85)
        c=lerp(c,float3(1,.96,.9),.18+.59*day);
    float bx=floor((p.x+t*4)/5)*5;
    float peak=94-32*abs(sin(bx*.03926991))-11*sin(bx*.11780972);
    if(p.y>peak) c=lerp(c,(p.y<peak+6 && peak<66? bbColor(0xf1faff):bbColor(0x668eb5))*light,.78);
    [unroll] for(int layer=0;layer<2;layer++){
        float x=frac((p.x+floor(t*(8+4*layer)))/160)*160;
        float id=floor(x/20);
        float b=103+layer*10-8*sin(id*.785398);
        float h=b-17-floor(hash(float2(id,layer))*20);
        float dx=abs(frac(x/20)*20-10);
        if(p.y>=b || (dx<2 && p.y>=h) || (dx<=9 && p.y>=h+floor(dx/6)*6 && p.y<h+18))
            c=lerp(c,(layer==0?bbColor(0x428b92):bbColor(0x246961))*light,.76);
    }
    float x=frac((p.x+scroll)/960)*960;
    float y=p.y-bbFloor(x);
    float2 world=float2(x,p.y);
    float r=hash(floor(world/2)), grain=hash(world);
    float cell=floor(x/80), dx=frac(x/80)*80-40;
    float high=56+floor(hash(float2(cell,43))*4)*8;
    float cy=y+high, width=abs(dx);
    if(width<7 && cy>=0) {
        c=(dx< -4?bbColor(0xbc7846):dx>3?bbColor(0x502d34):bbColor(0x905235))*(.7+.45*hash(floor(world/float2(2,9))))*light;
    }
    if(cy>=-14 && cy<22 && width<(cy< -6?15:cy<12?30:23) && (r>.06 || width<14)){
        float v=r*.38+grain*.14+hash(floor(world/6))*.34-cy*.017-dx*.003;
        float3 leaves=v<.16?bbColor(0x16483c):v<.43?bbColor(0x217344):v<.68?bbColor(0x50aa44):bbColor(0xa3db4e);
        if(cell==3||cell==7||cell==10) leaves=lerp(bbColor(0x932f42),bbColor(0xffcb4c),saturate(v+.13));
        c=leaves*light;
        if(r>.987 && cy>4) c=bbColor(0xef473c)*light;
    }
    float u=frac(x/16)*16, seed=hash(float2(floor(x/16),5));
    if(y<0 && y>-3-floor(grain*5) && seed>.33) c=bbColor(0x77bd38)*light;
    if(seed<.33 && y>=-8 && y<0){
        if(abs(u-8)<2)c=bbColor(0xffdeb2)*light;
        if(abs(u-8)<(y< -6?3:5) && y< -3)c=(r>.83?bbColor(0xfff3d5):bbColor(0xf34632))*light;
    }
    if(y>=0){
        float d=y+floor(hash(floor(world/4))*4);
        float3 dirt=lerp(bbColor(0x663e37),bbColor(0xb3774b),r*.8+grain*.2);
        if(d>29) {
            dirt=lerp(bbColor(0x333045),bbColor(0x776980),r*.6+grain*.25);
            if(hash(floor(world/12))>.78 && r>.74) dirt=bbColor(0x48ebed);
        }
        if(d<7) dirt=lerp(bbColor(0x307331),bbColor(0x8fca39),r);
        if(y<2) dirt=bbColor(0xb3e655);
        c=dirt*light*(1-.5*saturate(y/45))*(u==0||frac(y/16)==0?.86:1);
    }
    // Feet follow the same height function as the blocks. Jump before each ledge.
    float foot=scroll+136, edge=floor((foot+40)/80)*80;
    float f=saturate((foot-edge+11)/22);
    float base=lerp(bbFloor(edge-1),bbFloor(edge),f)-68*f*(1-f);
    float2 q=p-float2(136,round(base));
    float stepX=round(5*sin(t*6.2831853));
    float3 ink=bbColor(0x221b32), amber=bbColor(0xffa529);
    float3 bodyLight=lerp(light,float3(1,1,1),.38);
    [unroll] for(int j=0;j<2;j++){
        float2 leg=q;
        leg.x-=round((j==0?1:-1)*stepX*saturate((q.y+12)/10));
        if(bbRect(leg,-3,-12,6,12)) c=(leg.y>=-3?ink:bbColor(j==0?0x263250:0x40577a))*bodyLight;
    }
    q.y+=round(abs(stepX)*.24);
    if(bbRect(q,-10,-23,6,12))c=bbColor(0x733d32)*bodyLight;
    if(bbRect(q,-6,-24,12,14))c=(q.x< -3?bbColor(0x136672):bbColor(0x23b3a3))*bodyLight;
    if(bbRect(q,-9,-37,18,15))c=(q.y< -35?bbColor(0xffdf5c):q.x< -6?bbColor(0xc65c21):amber)*bodyLight;
    if(bbRect(q,-3,-32,12,9))c=ink;
    if(bbRect(q,0,-30,2,4)||bbRect(q,6,-30,2,4))c=bbColor(0x99ffff);
    if(bbRect(q,-8,-23,15,3)||bbRect(q,-19,-23+round(2*sin(a*32+q.x*.4)),12,3)) c=bbColor(0xff4234)*bodyLight;
    if(bbRect(q,-2,-19,14,5))c=(q.x>=8?amber:bbColor(0x20918c))*bodyLight;
    float2 lamp=q-float2(13,-11+round(stepX*.23));
    if(bbRect(lamp,-3,-5,7,9))c=ink;
    if(bbRect(lamp,-2,-3,5,5))c=bbColor(0xffef89);
    c+=float3(1,.54,.11)*exp(-length(lamp)*.112)*(1.2-day+.08*sin(a*41));
    return float4(c,1);
}

// Midnight Pursuit. Travel along four straights joined by tangent quarter circles.
// xy is the axle centre, zw is the forward vector.
float4 mpRoute(float t,float radius) {
    float k=floor(frac(t*.25)*4);
    float arc=radius*1.57079633;
    float d=frac(t)*(180+arc);
    float a=max(0,d-180)/radius;
    float2 dir=float2(cos(a),sin(a));
    float2 p=float2(70+min(180,d),70)+radius*float2(dir.y,-dir.x)-160;
    [unroll] for(int i=0;i<3;i++) if(k>i){
        dir=float2(-dir.y,dir.x);
        p=float2(-p.y,p.x);
    }
    return float4(p+160,dir);
}
float3 mpAuto(float3 c,float2 pt,float4 car,int style,float t) {
    float2 d=pt-car.xy;
    float2 p=float2(dot(d,car.zw),dot(d,float2(-car.w,car.z)));
    float x=p.x,y=abs(p.y);
    float3 paint=style==0?bbColor(0xff4136):style==1?bbColor(0xd2e2f4):style==2?bbColor(0xffad23):bbColor(0x38cfc1);
    float3 dark=bbColor(0x090f1d);
    float3 flash=sin(t*9.424778)>0?float3(.08,.38,1):float3(1,.04,.11);
    if(style==1)c+=flash*.56*exp(-length(d)*.054);
    if(x>14)c+=float3(.66,.81,.77)*saturate(1-(x-14)/50)*saturate(1-abs(y-5)/(3+.23*(x-14)));
    if(x< -12)c+=float3(.76,.015,.014)*exp(-abs(y-5)*.35+(x+12)*.13);
    if(abs(x+2)<18 && abs(p.y-2)<10)c*=.44;
    if(abs(x)<17 && y<8 && abs(x)+y<23) {
        c=paint*(1-.24*step(5,y)-.25*step(0,p.y));
        if(y>7||abs(x)>16)c=dark;
        if(abs(x+1)<10 && y<6.6)c=dark;
        if(abs(x+1)<9 && y<5.6)c=lerp(bbColor(0x142036),bbColor(0x5284a4),frac((x+p.y*.45)*.083));
        if(abs(x+2)<5 && y<6)c=paint;
        if(style==0 && y<3 && y>1 && (abs(x+2)<5||x>9||x< -11)) c=bbColor(0xffdfaf);
        if(style==1){
            if(abs(x+2)<2 && y<6)c=p.y>0?float3(1,.03,.07):float3(.02,.36,1);
            c+=flash*exp(-abs(x+2)*.32);
        }
        if(style==2 && abs(x+2)<2 && y<4)c=float3(1,.99,.63);
        if(x>13 && y>3 && y<6.5)c=float3(1,1,.9);
        if(x< -14 && y>2 && y<6.5)c=float3(1,.04,.03);
        if(abs(x+13)<1 && style==0)c=dark;
    }
    return c;
}
float4 pursuit(float4 pos:SV_Position):SV_Target {
    float t=fmod(time,20), phase=t/5+.25;
    float4 hero=mpRoute(phase,54);
    float2 cam=lerp(hero.xy,mpRoute(phase+.24,54).xy,.52);
    float2 p=floor((pos.xy-.5*res)*225/res.y+cam)+.5;
    float2 block=floor(p/320), local=frac(p/320)*320-160;
    float2 road=160-abs(local);
    float v=min(road.x,road.y), u=max(road.x,road.y);
    float grain=hash(p), r=hash(block);
    float3 c=bbColor(0x293044)*(.77+.28*grain+.13*noise(p/12));
    float3 neon=r<.33?bbColor(0xff447c):r<.65?bbColor(0x27dfff):bbColor(0xffac42);
    if(u>52){
        if(v<2 && v>1)c=bbColor(0xffba57);
        if(abs(v-29)<.9 && frac(u/20)<.53)c=bbColor(0xa7b5c4);
        if(v>46)c=bbColor(0xd3caaf);
        if(u<62 && v<46 && frac(v/7)<.57)c=bbColor(0xadb7c6);
        if(u>65 && u<67 && v<46)c=bbColor(0xc9c6bf);
    }
    if(v>48){
        c=bbColor(0x535772)*(.87+.21*grain);
        if(min(frac(p.x/12),frac(p.y/12))<.07)c*=.68;
        if(v<51)c=frac(u/10)<.5?bbColor(0xd33d58):bbColor(0xffe7c6);
        float2 tile=abs(frac((local+32)/64)*64-32);
        float2 lamp=float2(v-55, road.x>road.y ? tile.x:tile.y);
        float l=length(lamp);
        if(l<3)c=bbColor(0xffed9c);
        if(v>66)c*=.44;
        // Facades, lit window rows and a raised roof parapet.
        if(v>70){
            c=bbColor(0x171933);
            float along=road.x>road.y?local.x:local.y;
            if(frac(along/10)<.68 && frac(v/7)<.55 && hash(float2(floor(along/10),floor(v/7)))>.25)
                c=lerp(neon,bbColor(0xffffcb),.35)*.85;
            if(v<72 || v>84)c=neon;
            if(v>86){
                c=lerp(bbColor(0x323351),bbColor(0x515974),r)*(.8+grain*.19);
                if(v<89)c=bbColor(0x878ba6);
                if(v>91 && v<94)c*=.55;
                tile=abs(abs(local)-39);
                if(tile.x<15 && tile.y<13){
                    c=bbColor(0x161f32);
                    if(tile.x<13 && tile.y<11)c=bbColor(0x71788d);
                    if(length(tile)<9)c=frac(atan2(tile.y,tile.x)*1.92+t*2)<.47?bbColor(0x293048):bbColor(0x121834);
                }
            }
        }
        c+=float3(1,.59,.23)*exp(-l*.119)+neon*.38*exp(-abs(v-72)*.14);
    }
    if(v<=48){
        float l=length(float2(v-55,abs(frac((u+32)/64)*64-32)));
        c+=float3(.93,.52,.24)*exp(-l*.093);
    }
    // Two-way traffic on the outer lanes.
    [unroll] for(int i=0;i<4;i++){
        float4 taxi=mpRoute(i+.64-phase,85);
        taxi.zw=-taxi.zw;
        c=mpAuto(c,p,taxi,i%2+2,t);
    }
    c=mpAuto(c,p,mpRoute(phase-.56+.04*sin(t*1.256637),44),1,t+.19);
    c=mpAuto(c,p,mpRoute(phase-.32+.04*cos(t*1.5707963),57),1,t);
    c=mpAuto(c,p,hero,0,t);
    return float4(c*(1-.42*dot(pos.xy/res-.5,pos.xy/res-.5)),1);
}
