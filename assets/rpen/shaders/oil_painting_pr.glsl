#version 100
precision mediump float;

varying vec2 uv;
uniform sampler2D screenTexture;
uniform float radius;
uniform vec2 screenSize;
uniform float sampleCount;

vec4 getcolor(vec2 uv)
{
    return texture2D(screenTexture, uv);
}

void main()
{

    float stepW = radius / sampleCount;
    float stepH = radius / sampleCount;


    vec3 colorSum = vec3(0.0);
    vec3 maxColor = vec3(0.0);
    int maxCount = 0;


    for (float i = -sampleCount; i <= sampleCount; i++)
    {
        for (float j = -sampleCount; j <= sampleCount; j++)
        {

            vec2 offset = vec2(i * stepW, j * stepH);
            vec3 sampleColor = getcolor(uv + offset).rgb;


            colorSum += sampleColor;


            int count = 0;
            for (float m = -1.0; m <= 1.0; m++)
            {
                for (float n = -1.0; n <= 1.0; n++)
                {
                    vec3 compareColor = getcolor(uv + vec2(m * stepW, n * stepH)).rgb;
                    if (distance(sampleColor, compareColor) < 0.1)
                    {
                        count++;
                    }
                }
            }

            if (count > maxCount)
            {
                maxCount = count;
                maxColor = sampleColor;
            }
        }
    }


    vec3 finalColor = mix(colorSum / float((2.0 * sampleCount + 1.0) * (2.0 * sampleCount + 1.0)), maxColor, 0.6);
    gl_FragColor = vec4(finalColor, 1.0);
}
