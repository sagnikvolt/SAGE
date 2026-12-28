// The app's own pictures: cards that tilt and catch light, the large view, and the soft glow behind them.
cbuffer Panel : register(b0) {
    float4 box;    // corner and size, in pixels
    float4 uv;     // the part of the picture to show
    float2 tilt; float radius; float alpha;
    float2 light; float shine; float shadow;   // `light`: from the middle, in pixels
    float4 fade;   // invisible above x and below w, solid from y to z
    float4 ring;   // colour and strength of the line around it
    float shade; float unit; float melt; float edge;
    float spin; float grey; float dusk; float spare;   // turned by so much; without its colours; darker towards the foot
};
Texture2D<float4> image : register(t0);
SamplerState smooth : register(s0);

float corner(float2 p, float2 size, float r) {
    float2 d = abs(p) - size + r;
    return min(max(d.x, d.y), 0) + length(max(d, 0)) - r;
}

float4 panel(float4 pos : SV_Position) : SV_Target {
    float2 size = box.zw * 0.5;
    float2 p = pos.xy - box.xy - size;
    float2 way = float2(cos(spin), sin(spin));
    p = float2(dot(p, way), dot(p, float2(-way.y, way.x)));
    p *= 1 + dot(p, tilt) / (900 * unit);      // seen from a point in front of the window
    float d = corner(p, size, radius);
    float2 t = p / box.zw + 0.5;
    float3 c = image.SampleLevel(smooth, lerp(uv.xy, uv.zw, saturate(t)), 0).rgb;

    c = lerp(c, dot(c, float3(0.3, 0.59, 0.11)) * 0.55, grey);
    c *= 1 - dusk * (0.22 + 0.58 * smoothstep(0.30, 0.78, t.y));

    // Light under the mouse, and along the edge nearest to it
    float2 l = (p - light) / box.z;
    float glow = exp(-dot(l, l) * 7) * shine;
    c += glow * 0.20 * (1.15 - c);
    float line_ = saturate(1.5 * unit + d) * saturate(1 - d);
    c = lerp(c, 1, saturate(edge * line_ * (0.13 + 0.75 * glow)));

    // Darker where words stand on the large view
    float2 s = float2(1 - smoothstep(0.08, 0.60, t.x), smoothstep(0.12, 0.62, t.y));
    c *= 1 - shade * max(s.x * s.y * 0.72, (1 - smoothstep(0, 0.22, t.y)) * 0.45);

    float inside = saturate(0.5 - d) * (1 - smoothstep(0, 1, saturate((t.y - melt) / max(1 - melt, 0.001))));
    float4 o = float4(c * inside, inside);
    float outline = saturate(d - 1.5 * unit + 0.5) * saturate(4.0 * unit - d + 0.5);
    float r = ring.a * outline;
    o += float4(ring.rgb * r, r) * (1 - o.a);
    float under = corner(p - float2(0, 9 * unit), size, radius);
    float dark = shadow * pow(1 - smoothstep(-10 * unit, 34 * unit, under), 2) * 0.6;
    o.a += dark * (1 - o.a) * (1 - saturate(0.5 - d) * step(melt, 0.999));
    return o * alpha * smoothstep(fade.x, fade.y, pos.y) * (1 - smoothstep(fade.z, fade.w, pos.y));
}

// A tiny, very soft copy of the wallpaper. Each one is mixed into the last, so the glow never jumps or flickers.
float4 soften(float4 pos : SV_Position) : SV_Target {
    float3 sum = 0;
    float total = 0;
    for (int y = -4; y <= 4; y++) {
        for (int x = -4; x <= 4; x++) {
            float2 o = float2(x, y) * 0.045;
            float w = exp(-dot(o, o) * 28);
            float3 c = image.SampleLevel(smooth, saturate(pos.xy / box.zw + o), 0).rgb;
            sum += c * c * w;
            total += w;
        }
    }
    return float4(sum / total, 1) * alpha;
}

// The light behind everything, made from the glow. It is so soft that a small picture of it is enough.
float4 mist(float4 pos : SV_Position) : SV_Target {
    float2 t = pos.xy / box.zw;
    float2 texel = float2(1 / 32.0, 1 / 18.0) * 0.75;
    float3 c = 0;
    for (int i = 0; i < 4; i++) {
        c += image.SampleLevel(smooth, t * 0.94 + 0.03 + (float2(i & 1, i >> 1) - 0.5) * texel * 2, 0).rgb;
    }
    c = sqrt(max(c * 0.25, 0));
    float grey = dot(c, float3(0.3, 0.59, 0.11));
    c = max(lerp(grey, c, 1.25), 0) / (0.55 + grey);          // bright and dark wallpapers glow about the same
    return float4(ring.rgb + c * lerp(0.22, 0.12, smoothstep(0.1, 1, t.y)), 1);
}

float noise(float2 p) { return frac(52.9829189 * frac(dot(p, float2(0.06711056, 0.00583715)))); }

// The same over the whole window. The noise hides the steps between its dark colours.
float4 ambient(float4 pos : SV_Position) : SV_Target {
    return float4(image.SampleLevel(smooth, pos.xy / box.zw, 0).rgb + (noise(pos.xy) - 0.5) / 255, 1);
}

// The app's sign while a wallpaper is prepared: hills under northern lights, in that wallpaper's colour.
// `uv.x` is the time, `uv.y` how far the lights have risen.
float4 emblem(float4 pos : SV_Position) : SV_Target {
    float2 size = box.zw * 0.5;
    float2 p = pos.xy - box.xy - size;
    float d = corner(p, size, radius);
    float2 t = p / box.w + 0.5;                 // as high as wide, also while it grows wider
    float time = uv.x, up = uv.y;
    float far = 0.585 - 0.065 * cos((t.x - 0.66) * 8.73);
    float near = 0.625 + 0.275 * smoothstep(0.36, 0.95, t.x) - 0.02 * cos((t.x - 0.15) * 9);

    float3 light = ring.rgb;
    float3 night = lerp(float3(0.045, 0.055, 0.125), light, 0.10);
    float3 c = night * (1.35 - 0.75 * t.y);
    // Curtains: brightest just above the far hill, and fading upwards
    float x = t.x + 0.018 * sin(time * 0.9 + t.y * 5) + 0.012 * sin(time * 0.6 + t.x * 9);
    float folds = 0.30 + 0.70 * pow(0.5 + 0.5 * sin(x * 21 + 0.8 * sin(time * 0.35 + x * 4)), 2) * (0.75 + 0.25 * sin(x * 9 - time * 0.5));
    float above = far - t.y;
    float reach = max(0.05, 0.36 * up);
    float glow = exp(-max(above, 0) / reach) * smoothstep(-0.02, 0.035, above) * folds * saturate(up * 1.6);
    float high = saturate(above / 0.45);
    c += lerp(light, light.bgr * 0.35 + float3(0.12, 0.10, 0.32), high) * glow * 1.15;
    float2 cell = floor(t * 26), in_cell = frac(t * 26) - 0.5;
    float star = frac(sin(dot(cell, float2(12.9898, 78.233))) * 43758.5453);
    c += (star > 0.955) * smoothstep(0.16, 0.02, length(in_cell)) * (0.45 + 0.35 * sin(time * 2 + star * 900)) * smoothstep(0.5, 0.2, t.y);
    float soft = 1.0 / box.w;
    c = lerp(c, lerp(night, light, 0.10) * 1.25, saturate((t.y - far) / soft + 0.5));
    c = lerp(c, night * 0.30, saturate((t.y - near) / soft + 0.5));

    float line_ = saturate(1.5 * unit + d) * saturate(1 - d);
    c = lerp(c, 1, line_ * 0.16 * edge);
    float inside = saturate(0.5 - d);
    float4 o = float4(c * inside, inside);
    // Its light on what is around it
    float around = exp(-max(d, 0) / (24 * unit)) * smoothstep(58 * unit, 12 * unit, d) * (1 - inside) * shadow * up;
    float under = corner(p - float2(0, 10 * unit), size, radius);
    o.a += 0.5 * shadow * pow(1 - smoothstep(-10 * unit, 34 * unit, under), 2) * (1 - inside);
    o.rgb += light * around * 0.16;
    return o * alpha;
}
