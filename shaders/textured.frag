#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_tex;
uniform vec4 u_screen;
uniform vec4 u_panel;
uniform vec4 u_uvrect;
uniform float u_alpha;
out vec4 fragColor;
void main() {
    vec2 uv_flip = vec2(v_uv.x, 1.0 - v_uv.y);
    vec2 px = uv_flip * u_screen.zw + u_screen.xy;
    vec2 local = (px - u_panel.xy) / u_panel.zw;
    if (local.x < 0.0 || local.y < 0.0 || local.x > 1.0 || local.y > 1.0) discard;
    vec2 tuv = mix(u_uvrect.xy, u_uvrect.zw, local);
    vec4 c = texture(u_tex, tuv);
    c.a *= u_alpha;
    fragColor = c;
}