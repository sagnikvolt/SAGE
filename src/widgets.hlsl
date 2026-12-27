// One layer of a widget, moved by the graphics card.
cbuffer Sprite : register(b0) {
    float4 turn;    // from the screen back to the layer
    float2 middle;  // where the layer's middle is, in pixels
    float2 size;    // of the layer, in pixels
    float4 part;    // what is shown of it: left, top, right and bottom, from 0 to 1
    float alpha; float shine; float wave; float wave_length;
    float phase; float soft;
    float surface; float tilt;  // where water ends in a glass, in pixels from above, and how much higher it is at one side
};
Texture2D<float4> layer : register(t0);
SamplerState smooth : register(s0);

float4 sprite(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy - middle;
    float2 q = float2(dot(turn.xy, p), dot(turn.zw, p)) + size * 0.5;
    q.x += wave * sin(q.y / wave_length * 6.2832 + phase) * saturate(q.y / size.y);   // held at its upper edge
    float2 t = q / size;
    float4 from = part.xyxy * float4(size, 0, 0) - 0.5 * soft, to = part.zwzw * float4(size, 0, 0) + 0.5 * soft;
    float2 low = saturate((q - from.xy) / soft), high = saturate((to.xy - q) / soft);
    // Edges that are not cut stay as they were painted
    low = part.xy > 0 ? low : saturate(q + 0.5);
    high = part.zw < 1 ? high : saturate(size - q + 0.5);
    float4 c = layer.SampleLevel(smooth, t, 0) * low.x * low.y * high.x * high.y;
    // Water ends at its surface, which shines a little
    float deep = q.y - surface - tilt * ((t.x - 0.5) * 2 + 0.25 * sin(t.x * 9.4));
    c *= saturate(deep + 0.5);
    c.rgb += exp(-deep * deep / (soft * soft * 2)) * 0.35 * (c.a - c.rgb);
    float band = (t.x + (t.y - 0.5) * 0.25 - shine) * 9;
    c.rgb += exp(-band * band) * 0.45 * (c.a - c.rgb);
    return c * alpha;
}
