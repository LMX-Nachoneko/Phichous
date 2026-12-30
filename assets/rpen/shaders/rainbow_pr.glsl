#version 100
precision mediump float;

varying vec2 uv;
uniform vec2 screenSize;
uniform sampler2D screenTexture;
uniform float power;

void main() {
    vec2 uvCoord = uv;

    vec4 textureColor = texture2D(screenTexture, uvCoord);


    float coordFactor = mod(uvCoord.x + uvCoord.y, 1.0);


    vec3 rainbowColor = vec3(sin(6.2831 * coordFactor), sin(6.2831 * (coordFactor + 0.33)), sin(6.2831 * (coordFactor + 0.66)));


    rainbowColor = 0.5 * rainbowColor + 0.5;


    vec4 finalColor = vec4(mix(textureColor.rgb, rainbowColor, power), textureColor.a);

    gl_FragColor = finalColor;
    gl_FragColor.a = 1.0;
}
