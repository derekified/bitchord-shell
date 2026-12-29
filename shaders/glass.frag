#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_blur;
uniform vec2 u_screen;
uniform vec4 u_panel;
uniform vec4 u_tint;
uniform vec4 u_rim;
uniform vec4 u_params;
out vec4 fragColor;

float roundedBox(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

void main() {
    vec2 px = vec2(v_uv.x * u_screen.x, (1.0 - v_uv.y) * u_screen.y);
    vec2 halfSize = u_panel.zw * 0.5;
    vec2 local = px - (u_panel.xy + halfSize);
    float d = roundedBox(local, halfSize, u_params.x);
    float alpha = clamp(0.5 - d, 0.0, 1.0);
    if (alpha <= 0.0) discard;

    float e = 1.0;
    vec2 n = normalize(vec2(
        roundedBox(local + vec2(e, 0.0), halfSize, u_params.x) - roundedBox(local - vec2(e, 0.0), halfSize, u_params.x),
        roundedBox(local + vec2(0.0, e), halfSize, u_params.x) - roundedBox(local - vec2(0.0, e), halfSize, u_params.x)) + 1e-5);

    float bezel = u_params.z;
    float edge = 1.0 - clamp(-d / bezel, 0.0, 1.0);
    vec2 offset = -n * edge * edge * bezel * 0.8;
    vec2 uv = (px + offset) / u_screen;
    vec3 c = texture(u_blur, vec2(uv.x, 1.0 - uv.y)).rgb;

    float l = dot(c, vec3(0.2126, 0.7152, 0.0722));
    c = clamp(mix(vec3(l), c, u_params.y), 0.0, 1.0);
    c = mix(c, u_tint.rgb, u_tint.a);

    float rimW = u_params.w;
    float rim = 1.0 - smoothstep(0.0, rimW, -d);
    float light = 0.55 + 0.45 * abs(dot(n, normalize(vec2(-0.6, -0.8))));
    c = mix(c, u_rim.rgb, rim * u_rim.a * light);
    c += vec3(0.04) * edge * (1.0 - rim);

    fragColor = vec4(c, alpha);
}
