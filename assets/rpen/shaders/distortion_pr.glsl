#version 100
precision mediump float;

varying vec2 uv;
uniform sampler2D screenTexture;
uniform float progress;
uniform float power;
uniform vec2 screenSize;
uniform float time;

void main()
{

    vec2 center = vec2(0.5, 0.5);


    vec2 direction = uv - center;


    float distance = length(direction);


    float angle = progress * distance * power;


    float sinAngle = sin(angle);
    float cosAngle = cos(angle);
    vec2 twistedCoord = vec2(
        direction.x * cosAngle - direction.y * sinAngle,
        direction.x * sinAngle + direction.y * cosAngle
    );


    vec2 finalUV = center + twistedCoord;


    vec4 color = texture2D(screenTexture, finalUV);


    gl_FragColor = color;
    gl_FragColor.a = 1.0;
}
