#version 300 es
precision highp float;
in vec2 v_uv;
uniform vec4 u_screen;
uniform vec4 u_panel;
uniform vec4 u_color;
uniform float u_corner;
out vec4 fragColor;

float roundedBox(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

void main() {
    vec2 screen = u_screen.zw;
    vec2 px = vec2(v_uv.x * screen.x, (1.0 - v_uv.y) * screen.y);
    vec2 center = u_panel.xy + u_panel.zw * 0.5;
    vec2 halfSize = u_panel.zw * 0.5;
    float d = roundedBox(px - center, halfSize, u_corner);
    float alpha = 1.0 - smoothstep(-0.5, 0.75, d);
    fragColor = vec4(u_color.rgb, u_color.a * alpha);
}