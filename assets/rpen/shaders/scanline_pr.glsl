#version 100
precision highp float;

varying vec2 uv;

uniform sampler2D screenTexture;
uniform vec2 screenSize;
uniform float time;
uniform float power;

void main()
{

    vec4 color = texture2D(screenTexture, uv);


    float scanline = sin((uv.y * 800.0 + time * 5.0) * 3.14159 * 2.0);
    float intensity = 1.0 - power * (scanline * 0.5 + 0.5);


    color.rgb *= intensity;


    gl_FragColor = color;
    gl_FragColor.a = 1.0;
}
