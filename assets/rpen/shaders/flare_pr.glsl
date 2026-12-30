#version 100
precision mediump float;

uniform vec2 lightpos;
uniform float power;

varying vec2 uv;
uniform sampler2D screenTexture;
uniform vec2 screenSize;
uniform float time;

void main()
{
    vec2 norm_uv = (uv * screenSize - screenSize * 0.5) / screenSize.y;
    vec2 norm_lightpos = (lightpos * screenSize - screenSize * 0.5) / screenSize.y;


    vec4 color = texture2D(screenTexture, uv);


    float distance = length(norm_uv - norm_lightpos);


    float glow = power / (distance * distance);


    vec3 finalColor = color.rgb + vec3(glow);


    gl_FragColor = vec4(finalColor, 1.0);
}
