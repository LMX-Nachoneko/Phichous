#version 100
precision mediump float;

varying vec2 uv;
uniform sampler2D screenTexture;
uniform vec2 screenSize;
uniform float strength;
uniform float time;

vec4 getcolor(vec2 uv)
{
    return texture2D(screenTexture, uv);
}

void main()
{

    vec2 uv = uv;
    vec4 originalColor = texture2D(screenTexture, uv);


    vec2 offset = vec2(1.0 / screenSize.x, 1.0 / screenSize.y);


    vec4 colorTL = getcolor(uv + vec2(-offset.x, -offset.y));
    vec4 colorBR = getcolor(uv + vec2(offset.x, offset.y));


    vec4 embossColor = colorTL - colorBR;


    embossColor += vec4(0.5, 0.5, 0.5, 1.0);


    embossColor = clamp(embossColor, 0.0, 1.0);


    vec4 finalColor = mix(originalColor, embossColor, strength);


    gl_FragColor = finalColor;
    gl_FragColor.a = 1.0;
}
