#version 100
precision highp float;

varying vec2 uv;
uniform sampler2D screenTexture;
uniform float time;

const float noiseIntensity = 0.2;
const float stripeIntensity = 800.0;
const float sepiaIntensity = 0.5;
const mat3 sepia = mat3(
    0.393, 0.349, 0.272,
    0.769, 0.686, 0.534,
    0.189, 0.168, 0.131);

const float flickerFrequency = 0.0;

vec4 getcolor(vec2 uv)
{
	return texture2D(screenTexture, uv);
}

float dynamicNoise(vec2 uv, float time)
{
    return fract(sin(dot(uv + time, vec2(12.9898, 78.233))) * 43758.5453);
}

float vignette(vec2 uv)
{
    vec2 dist = uv - vec2(0.5);
    return smoothstep(0.7, 0.1, dot(dist, dist) * 0.8);
}

vec3 chromaticAberration(vec2 uv)
{
    float offset = 0.002;
    float r = getcolor(uv + vec2(offset, 0.0)).r;
    float g = getcolor(uv + vec2(0,0)).g;
    float b = getcolor(uv + vec2(offset, 0.0)).b;
    return vec3(r, g, b);
}

float screenFlicker(float time)
{
    return 0.9 + 0.1 * sin(time * flickerFrequency);
}

void main()
{
	vec4 color = texture2D(screenTexture, uv);


    vec3 colorWithCA = chromaticAberration(uv);


    float n = dynamicNoise(uv, time * 10.0);
    vec3 result = mix(colorWithCA, vec3(n), noiseIntensity);


    vec2 sc = vec2((sin(uv.y * stripeIntensity) + 1.0) / 2.0, (cos(uv.y * stripeIntensity) + 1.0) / 2.0);
    result += colorWithCA * sc.xyx;


    mat3 sepiaDiff = mat3(1.0) + sepiaIntensity * (sepia - mat3(1.0));
    result = sepiaDiff * result;


    result *= vignette(uv);


    result *= screenFlicker(time);


	float down = -time * 0.5;
    float up = -time * 0.5 + 0.15;
    down = mod(down, 1.0);
    up = mod(up, 1.0);

    if (up >= down && uv.y == clamp(uv.y, down, up))
        result = mix(result, vec3(0.0), 0.2);

    if (up < down && (uv.y <= up || uv.y >= down))
        result = mix(result, vec3(0.0), 0.2);


    gl_FragColor = vec4(result, 1.0);
}
