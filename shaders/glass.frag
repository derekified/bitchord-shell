#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_wall;
uniform sampler2D u_blur;
uniform vec4 u_screen;
uniform vec4 u_panel;
uniform float u_corner;
uniform float u_glass_alpha;
uniform float u_rim;
uniform float u_refraction;
uniform float u_contrast;
uniform vec3 u_tint;
uniform float u_saturation;
out vec4 fragColor;

float roundedBoxSDF(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

void main() {
    vec2 uv_flip = vec2(v_uv.x, 1.0 - v_uv.y);
    vec2 px = uv_flip * u_screen.zw + u_screen.xy;
    vec2 center = u_panel.xy + u_panel.zw * 0.5;
    vec2 local = px - center;
    float d = roundedBoxSDF(local, u_panel.zw * 0.5, u_corner);
    float edge = smoothstep(1.5, -1.5, d);
    if (edge < 0.001) discard;

    vec2 uv = px / u_screen.zw;
    vec2 refr = (local / u_panel.zw) * u_refraction;
    vec3 sharp = texture(u_wall, clamp(uv + refr, 0.0, 1.0)).rgb;
    vec3 soft = texture(u_blur, clamp(uv + refr * 1.4, 0.0, 1.0)).rgb;
    float gray = dot(soft, vec3(0.2126, 0.7152, 0.0722));
    soft = mix(vec3(gray), soft, u_saturation);
    soft = (soft - 0.5) * u_contrast + 0.5;

    float frost = mix(0.35, 0.92, u_glass_alpha);
    vec3 glassBody = mix(sharp, soft, frost);

    float rimDist = abs(d);
    float spec = exp(-rimDist * u_rim) * (0.55 + 0.45 * u_glass_alpha);
    vec3 rimColor = vec3(1.0, 1.02, 1.08) * spec;

    vec3 outRgb = glassBody * (1.0 - u_tint * 0.15) + u_tint * 0.12 + rimColor;
    outRgb = mix(outRgb, outRgb * 0.85 + vec3(0.08), 1.0 - edge);
    fragColor = vec4(outRgb, edge);
}