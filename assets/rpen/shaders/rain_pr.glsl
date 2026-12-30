#version 100
precision highp float;

varying vec2 uv;
uniform vec2 screenSize;
uniform sampler2D screenTexture;
uniform float time;
uniform float density;
uniform float width;
uniform vec4 rainColor;
uniform float height;
uniform float speed;

float random(vec2 st) {
    return fract(sin(dot(st.xy, vec2(12.9898, 78.233))) * 43758.5453123);
}

void main() {

    vec4 bgColor = texture2D(screenTexture, uv);


    float total_rain_intensity = 0.0;

    vec2 fragCoord = gl_FragCoord.xy;


    for (float i = 0.0; i < density; i += 1.0) {

        float seed = random(vec2(i, i));
        float rand_speed = 0.7 + seed * 0.8;
        float rand_width = 0.5 + random(vec2(i, seed)) * 0.8;
        float rand_height = 0.8 + random(vec2(seed, i)) * 1.2;
        float rand_brightness = 0.8 + seed * 0.7;


        float drop_x = random(vec2(i, 0.0)) * screenSize.x;
        float drop_y_start = random(vec2(i, 1.0)) * screenSize.y * 1.5;

        float drop_y = mod(drop_y_start - time * 2000.0 * speed * rand_speed, screenSize.y * 1.5);
        vec2 dropPos = vec2(drop_x, drop_y);



        float dropWidth = width * 1000.0 * rand_width;
        float dropHeight = height * 1000.0 * rand_height;


        float dist_y = fragCoord.y - dropPos.y;
        float dist_x = abs(fragCoord.x - dropPos.x);

        if (dist_y > 0.0 && dist_y < dropHeight && dist_x < dropWidth) {
            float normalized_dist_y = dist_y / dropHeight;
            float normalized_dist_x = dist_x / dropWidth;
            float intensity = 1.0 - normalized_dist_y;
            intensity *= smoothstep(1.0, 0.1, normalized_dist_x);
            total_rain_intensity += intensity * rand_brightness;
        }
    }


    float final_intensity = clamp(total_rain_intensity, 0.0, 1.0);
    vec4 final_rain_color = vec4(rainColor.rgb, rainColor.a);
    gl_FragColor = mix(bgColor, final_rain_color, final_intensity * final_rain_color.a);
    gl_FragColor.a = 1.0;
}
