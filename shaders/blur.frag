#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_tex;
uniform vec2 u_texel;
uniform float u_sigma;
uniform float u_gamma;
out vec4 fragColor;

void main() {
    if (u_sigma <= 0.0) {
        vec2 o = u_texel;
        vec3 c = texture(u_tex, v_uv + vec2(-o.x, -o.y)).rgb
            + texture(u_tex, v_uv + vec2(o.x, -o.y)).rgb
            + texture(u_tex, v_uv + vec2(-o.x, o.y)).rgb
            + texture(u_tex, v_uv + vec2(o.x, o.y)).rgb;
        fragColor = vec4(pow(max(c * 0.25, vec3(0.0)), vec3(u_gamma)), 1.0);
        return;
    }
    float k = -0.5 / (u_sigma * u_sigma);
    vec3 acc = texture(u_tex, v_uv).rgb;
    float total = 1.0;
    for (int i = 1; i < 14; i += 2) {
        float a = float(i);
        float b = a + 1.0;
        float wa = exp(k * a * a);
        float wb = exp(k * b * b);
        float w = wa + wb;
        vec2 o = u_texel * (a + wb / max(w, 1e-6));
        acc += (texture(u_tex, v_uv + o).rgb + texture(u_tex, v_uv - o).rgb) * w;
        total += 2.0 * w;
    }
    fragColor = vec4(acc / total, 1.0);
}
