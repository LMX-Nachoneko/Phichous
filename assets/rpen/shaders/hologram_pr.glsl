#version 100
precision highp float;

varying vec2 uv;
uniform sampler2D screenTexture;
uniform float time;
uniform vec4 hologramColor;
uniform vec2 screenSize;

vec4 getcolor(vec2 uv)
{
    return texture2D(screenTexture, uv);
}

void main() {
    vec2 uv = uv;


    float offset = sin(uv.y * 40.0 + time * 5.0) * 0.004;
    vec4 color;
    color.r = getcolor(uv + vec2(offset, 0.0)).r;
    color.g = getcolor(uv).g;
    color.b = getcolor(uv - vec2(offset, 0.0)).b;


    float scanline = sin((uv.y + time * 0.5) * 100.0) * 0.1;
    color.rgb -= scanline;


    color *= hologramColor;


    float noise = fract(sin(dot(uv * time, vec2(12.9898, 78.233))) * 43758.5453);
    color.rgb += noise * 0.05;


    gl_FragColor = color;
    gl_FragColor.a = 1.0;
}
