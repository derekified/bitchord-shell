#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_blur;
uniform sampler2D u_sharp;
uniform vec2 u_screen;
uniform float u_scale;
uniform vec4 u_panel;
uniform vec4 u_shape;
uniform vec4 u_face;
uniform vec4 u_bend;
uniform vec4 u_light;
uniform vec4 u_cast;
uniform vec4 u_tint;
uniform vec4 u_press;
uniform vec4 u_extra;
out vec4 fragColor;

float roundedBox(vec2 p, vec2 b, float top, float bottom) {
    float r = p.y > 0.0 ? bottom : top;
    vec2 q = abs(p) - b + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

float shape(vec2 p) {
    return roundedBox(p, u_panel.zw * 0.5, u_shape.x, u_shape.y);
}

vec2 toUv(vec2 p) {
    vec2 uv = clamp(p / u_screen, vec2(0.0), vec2(1.0));
    return vec2(uv.x, 1.0 - uv.y);
}

vec3 frost(vec2 p) {
    if (u_extra.x <= 0.0) return texture(u_sharp, toUv(p)).rgb;
    return pow(max(texture(u_blur, toUv(p)).rgb, vec3(0.0)), vec3(1.0 / u_bend.w));
}

float profile(float within, float band) {
    float t = clamp(within / max(band, 1e-4), 0.0, 1.0);
    return 1.0 - sqrt(t * (2.0 - t));
}

float cover(float d, float px) {
    return 1.0 - smoothstep(-0.8 * px, 0.8 * px, d);
}

float line(float d, float width, float px) {
    float l = 7.0 * (cover(d - width * 0.173, px) + cover(d - width * 0.827, px)) + 16.0 * cover(d - width * 0.5, px);
    return max(l / 30.0 - cover(d, px), 0.0);
}

float edge(float x) {
    float a = abs(x) * 0.70710678;
    float t = 1.0 + a * (0.278393 + a * (0.230389 + a * (0.000972 + a * 0.078108)));
    float t2 = t * t;
    return 0.5 * (1.0 + sign(x) * (1.0 - 1.0 / (t2 * t2)));
}

float lumaOf(vec3 c) { return dot(c, vec3(0.2126, 0.7152, 0.0722)); }

void main() {
    vec2 px = vec2(v_uv.x * u_screen.x, (1.0 - v_uv.y) * u_screen.y);
    if (u_extra.z > 0.0) {
        float f = clamp((px.y - u_panel.y) / u_panel.w, 0.0, 1.0);
        float m = (1.0 - smoothstep(u_extra.w, 1.0, f)) * u_shape.w;
        vec3 c = mix(frost(px), u_tint.rgb, u_tint.a);
        fragColor = vec4(c, m);
        return;
    }
    vec2 halfSize = u_panel.zw * 0.5;
    vec2 center = u_panel.xy + halfSize;
    vec2 local = px - center;
    float dpx = shape(local);
    float d = dpx / u_scale;
    float dev = 1.0 / u_scale;
    float alpha = cover(d, dev);

    float e = 0.5 * u_scale;
    vec2 n = normalize(vec2(
        shape(local + vec2(e, 0.0)) - shape(local - vec2(e, 0.0)),
        shape(local + vec2(0.0, e)) - shape(local - vec2(0.0, e))) + 1e-6);

    float shade = u_cast.z * (1.0 - edge(shape(local - vec2(0.0, u_cast.x * u_scale)) / (max(u_cast.y, 0.1) * u_scale)));
    if (d < 2.5 && u_light.z > 0.0 && alpha < 1.0) {
        vec3 page = texture(u_sharp, toUv(px)).rgb;
        float hair = line(d, 0.85, dev) * min(u_light.z * mix(u_light.w, 1.0, 1.0 - abs(n.y)) / max(lumaOf(page), 0.35), 0.9);
        shade += (1.0 - shade) * hair;
    }
    if (alpha <= 0.0) {
        fragColor = vec4(0.0, 0.0, 0.0, shade * u_shape.w);
        return;
    }

    float halfMin = min(halfSize.x, halfSize.y);
    float within = max(-d, 0.0);
    float pull = halfMin * u_bend.y * profile(max(-dpx, 0.0), clamp(u_bend.x * u_scale, u_scale, halfMin));
    vec3 here = frost(px - n * pull);
    float parted = u_extra.y * pull / max(halfMin * u_bend.y, 1e-3);
    if (parted > 0.001) {
        here.r = frost(px - n * pull * (1.0 - parted)).r;
        here.b = frost(px - n * pull * (1.0 + parted)).b;
    }
    here *= 1.0 - u_bend.z;

    float luma = lumaOf(here);
    float chroma = max(max(here.r, here.g), here.b) - min(min(here.r, here.g), here.b);
    float sat = u_face.w * (1.0 - 0.38 * smoothstep(0.12, 0.72, chroma));
    vec3 seen = u_face.x > 0.0 ? clamp(vec3(u_face.x + luma * (u_face.y - u_face.z * luma)) + (here - luma) * sat, 0.0, 1.0) : here;

    float hm = halfMin / u_scale;
    if (within < 1.0 && u_face.x > 0.0) {
        float outer = max(16.0, hm * 0.5) * profile(within, max(16.0, hm * 0.4));
        seen = mix(seen, frost(px + n * outer * u_scale), 0.6 * (1.0 - within));
    }
    if (u_tint.a > 0.0) seen = mix(seen, clamp(u_tint.rgb * (0.75 + 0.5 * lumaOf(seen)), 0.0, 1.0), u_tint.a);

    if (d > -18.0) {
        float facing = -n.y;
        float flank = 1.0 - abs(facing);
        float bump = within < 7.0 ? smoothstep(0.0, 7.0, within) : 1.0 - smoothstep(7.0, 18.0, within);
        seen *= 1.0 - 0.019 * (max(facing, 0.0) * bump + flank * (1.0 - smoothstep(5.0, 17.0, within)));
        float shine = abs(facing * facing * facing);
        seen += (1.0 - seen) * u_light.y * shine * max(1.0 - within / 6.0, 0.0);
        seen = min(seen + u_light.x * shine * line(-d, 1.02, dev) / max(alpha, 1e-4), vec3(1.0));
    }

    bool crisp = u_extra.x <= 0.0;
    float reach = min(crisp ? 5.0 : 12.0, 0.6 * hm);
    if (within < reach) {
        float wash = 1.0 - within / reach;
        vec2 rimAt = px - n * dpx;
        vec2 ray = n * 60.0 * u_scale;
        vec3 far = frost(rimAt + ray);
        vec3 nearby = max(0.42 * frost(rimAt + ray * 0.33) + 0.34 * frost(rimAt + ray * 0.66) + 0.24 * far, 0.62 * far);
        float hue = max(max(nearby.r, nearby.g), nearby.b) - min(min(nearby.r, nearby.g), nearby.b);
        if (hue > 0.008) {
            vec3 delta = max(nearby - frost(rimAt), vec3(0.0));
            float peak = max(max(delta.r, delta.g), delta.b);
            if (peak > 0.0) {
                float bevel = line(-d, 1.2, dev) / max(alpha, 1e-4);
                vec2 off = (local - n * dpx) / halfSize;
                float glint = 1.0 - smoothstep(0.0, 0.75, abs(dot(off, vec2(-n.y, n.x))));
                seen += (1.0 - seen) * delta * (crisp ? 0.55 : inversesqrt(0.05 + peak)) * smoothstep(0.008, 0.075, hue) * (0.3 * wash * wash + (0.66 + 0.2 * glint) * bevel);
            }
        }
    }

    if (u_press.w > 0.0) {
        float glow = max(1.0 - length(px - u_press.xy) / u_press.z, 0.0);
        seen = mix(seen, vec3(1.0), glow * u_press.w);
    }

    float a = alpha + shade * (1.0 - alpha);
    fragColor = vec4(seen * alpha / max(a, 1e-4), a * u_shape.w);
}
