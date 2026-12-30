#version 100
precision mediump float;

varying vec2 uv;
uniform sampler2D screenTexture;

uniform float segments;
uniform vec2 center;
uniform float angle;

void main() {
    vec2 coord = uv;


    coord = coord - center;


    float theta = atan(coord.y, coord.x) + angle;


    float radius = length(coord);


    float segAngle = 3.1415926 * 2.0 / segments;
    theta = mod(theta, segAngle);
    theta = abs(theta - segAngle / 2.0);


    vec2 newUV = vec2(cos(theta), sin(theta)) * radius + center;


    vec4 color = texture2D(screenTexture, newUV);


    gl_FragColor = color;
    gl_FragColor.a = 1.0;
}
