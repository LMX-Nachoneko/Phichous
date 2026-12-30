#version 100
precision mediump float;

uniform sampler2D screenTexture;
uniform float time;
uniform float frequency;
uniform float amplitude;
uniform vec2 screenSize;

varying vec2 uv;

void main()
{
    vec2 offset = vec2(sin(uv.y * frequency + time) * amplitude, cos(uv.x * frequency + time) * amplitude);

    vec2 distortedUV = uv + offset;

    vec4 color = texture2D(screenTexture, distortedUV);

    gl_FragColor = color;
    gl_FragColor.a = 1.0;
}
