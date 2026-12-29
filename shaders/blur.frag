#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_tex;
uniform vec2 u_step;
out vec4 fragColor;
void main() {
    const float k[5] = float[5](0.227027, 0.1945946, 0.1216216, 0.054054, 0.016216);
    vec3 acc = texture(u_tex, v_uv).rgb * k[0];
    for (int i = 1; i < 5; i++) {
        vec2 o = u_step * float(i);
        acc += texture(u_tex, v_uv + o).rgb * k[i];
        acc += texture(u_tex, v_uv - o).rgb * k[i];
    }
    fragColor = vec4(acc, 1.0);
}
