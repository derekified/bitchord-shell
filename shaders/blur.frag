#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_tex;
uniform vec2 u_texel;
uniform vec2 u_dir;
out vec4 fragColor;
void main() {
    vec3 acc = vec3(0.0);
    float wsum = 0.0;
    const float k[5] = float[5](0.227027, 0.1945946, 0.1216216, 0.054054, 0.016216);
    for (int i = -4; i <= 4; i++) {
        float w = k[abs(i)];
        vec2 o = u_dir * u_texel * float(i);
        acc += texture(u_tex, v_uv + o).rgb * w;
        wsum += w;
    }
    fragColor = vec4(acc / wsum, 1.0);
}