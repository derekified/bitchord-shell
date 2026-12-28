#version 300 es
precision highp float;
in vec2 v_uv;
uniform vec4 u_color;
out vec4 fragColor;
void main() {
    fragColor = u_color;
}