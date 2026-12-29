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

void main() {
    float r = v_params.x;
    float mode = v_params.y;
    if (mode < 0.5) {
        float d = roundedBox(v_local, v_half, r);
        float a = clamp(0.5 - d, 0.0, 1.0);
        if (v_params.z > 0.0) {
            a *= clamp(0.5 + d + v_params.z, 0.0, 1.0);
        }
        fragColor = vec4(v_color.rgb, v_color.a * a);
    } else if (mode < 1.5) {
        float a = texture(u_atlas, v_uv).r;
        fragColor = vec4(v_color.rgb, v_color.a * a);
    } else if (mode < 2.5) {
        float d = roundedBox(v_local, v_half, r);
        float a = clamp(0.5 - d, 0.0, 1.0);
        vec4 t = texture(u_image, v_uv);
        if (v_params.z > 0.0) {
            float f = (v_local.y + v_half.y) / (2.0 * v_half.y);
            a *= 1.0 - smoothstep(1.0 - v_params.z, 1.0, f);
        }
        fragColor = vec4(t.rgb * v_color.rgb, t.a * v_color.a * a);
    } else if (mode < 3.5) {
        float d = roundedBox(v_local, v_half, r);
        float blur = max(v_params.z, 0.5);
        float a = 1.0 - smoothstep(-blur, blur, d);
        fragColor = vec4(v_color.rgb, v_color.a * a);
    } else {
        float d = roundedBox(v_local, v_half, r);
        float a = clamp(0.5 - d, 0.0, 1.0);
        float m = texture(u_image, v_uv).a;
        fragColor = vec4(v_color.rgb, v_color.a * m * a);
    }
}
