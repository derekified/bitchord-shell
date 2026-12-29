#version 300 es
precision highp float;
layout(location = 0) in vec2 a_pos;
layout(location = 1) in vec2 a_local;
layout(location = 2) in vec2 a_uv;
layout(location = 3) in vec4 a_color;
layout(location = 4) in vec2 a_half;
layout(location = 5) in vec4 a_params;
uniform vec2 u_screen;
out vec2 v_local;
out vec2 v_uv;
out vec4 v_color;
flat out vec2 v_half;
flat out vec4 v_params;
void main() {
    v_local = a_local;
    v_uv = a_uv;
    v_color = a_color;
    v_half = a_half;
    v_params = a_params;
    vec2 ndc = a_pos / u_screen * 2.0 - 1.0;
    gl_Position = vec4(ndc.x, -ndc.y, 0.0, 1.0);
}
