#version 100
precision highp float;
varying highp vec2 uv;

uniform sampler2D screenTexture;
uniform sampler2D blockMask;
uniform sampler2D composeRT;
uniform vec2 screenSize;
uniform vec4 outlineColor;
uniform float time;
uniform float readyPulse;
uniform float readySpeed;

const float maskPixelScale = 8.0;
float bitAt(float w, float bit) {
    return mod(floor(w / exp2(bit)), 2.0);
}
void main() {
    vec4 bg = texture2D(screenTexture, uv);
    vec2 s = max(floor(screenSize / maskPixelScale), vec2(1.0));
    vec2 q = (floor(uv * s) + 0.5) / s;
    float w = floor(texture2D(blockMask, q).r * 255.0 + 0.5);
    float readyOnly = abs(bitAt(w, 4.0) - bitAt(w, 5.0));
    float rd = readyOnly * texture2D(composeRT, uv).r;
    if (rd < 0.0001) {
        gl_FragColor = bg;
        return;
    }






    float flash = 1.0 + 0.5 * sin(time * readySpeed);
    float strength = readyPulse * flash * rd * rd * outlineColor.a;
    gl_FragColor = vec4(clamp(bg.rgb + vec3(strength), 0.0, 1.0), bg.a);
}
