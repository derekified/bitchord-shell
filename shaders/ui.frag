#version 300 es
precision highp float;
in vec2 v_local;
in vec2 v_uv;
in vec4 v_color;
flat in vec2 v_half;
flat in vec4 v_params;
uniform sampler2D u_atlas;
uniform sampler2D u_image;
out vec4 fragColor;

float roundedBox(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

float squircle(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + r;
    vec2 m = max(q, 0.0) / max(r, 1e-3);
    float k = pow(pow(m.x, 3.2) + pow(m.y, 3.2), 1.0 / 3.2) * r;
    return k + min(max(q.x, q.y), 0.0) - r;
}

float edge(float x) {
    float a = abs(x) * 0.70710678;
    float t = 1.0 + a * (0.278393 + a * (0.230389 + a * (0.000972 + a * 0.078108)));
    float t2 = t * t;
    return 0.5 * (1.0 + sign(x) * (1.0 - 1.0 / (t2 * t2)));
}

void main() {
    float r = v_params.x;
    float mode = v_params.y;
    float w = v_params.w;
    float d;
    if (w < 0.0) {
        d = squircle(v_local, v_half, r);
    } else {
        d = roundedBox(v_local, v_half, r);
    }
    float cover = clamp(0.5 - d, 0.0, 1.0);
    if (mode < 0.5) {
        float a = cover;
        if (v_params.z > 0.0) {
            a *= clamp(0.5 + d + v_params.z, 0.0, 1.0);
        }
        fragColor = vec4(v_color.rgb, v_color.a * a);
    } else if (mode < 1.5) {
        float a = texture(u_atlas, v_uv).r;
        fragColor = vec4(v_color.rgb, v_color.a * a);
    } else if (mode < 2.5) {
        float a = cover;
        vec4 t = texture(u_image, v_uv);
        if (v_params.z > 0.0) {
            float f = (v_local.y + v_half.y) / (2.0 * v_half.y);
            a *= 1.0 - smoothstep(1.0 - v_params.z, 1.0, f);
        }
        fragColor = vec4(t.rgb * v_color.rgb, t.a * v_color.a * a);
    } else if (mode < 3.5) {
        float blur = max(v_params.z, 0.5);
        float a = 1.0 - edge(d / blur);
        fragColor = vec4(v_color.rgb, v_color.a * a);
    } else if (mode < 4.5) {
        float m = texture(u_image, v_uv).a;
        fragColor = vec4(v_color.rgb, v_color.a * m * cover);
    } else {
        float c = cos(v_params.z);
        float s = sin(v_params.z);
        vec2 p = mat2(c, -s, s, c) * v_local;
        float len = max(v_half.x - r, 0.0);
        vec2 q = vec2(p.x - clamp(p.x, -len, len), p.y);
        float sd = length(q) - r;
        fragColor = vec4(v_color.rgb, v_color.a * clamp(0.5 - sd, 0.0, 1.0));
    }
}
