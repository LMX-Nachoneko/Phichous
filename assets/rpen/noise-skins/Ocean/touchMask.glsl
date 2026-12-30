#version 100
precision highp float;
varying highp vec2 uv;
uniform vec2 screenSize;
uniform int touchCount;
uniform vec4 touchPoints[32];
uniform float touchRadius;
uniform float touchReleaseDuration;

float touchHoverFromStage(vec4 touchPoint) {
    if (touchPoint.w > 0.5)
        return clamp(touchPoint.z / 0.10, 0.0, 1.0);
    if (touchReleaseDuration <= 0.0) return 0.0;
    return clamp(1.0 - touchPoint.z / touchReleaseDuration, 0.0, 1.0);
}

void main() {





    float aspect=screenSize.x/max(screenSize.y,1.0);
    float v=0.0;
    for (int i=0;i<32;++i) {
        if(i>=touchCount) break;
        vec4 tp=touchPoints[i];
        tp.z=touchHoverFromStage(tp);
        if(tp.z<=0.0001) continue;
        float d=length((uv-tp.xy)*vec2(aspect,1.0));
        float r=max(touchRadius*tp.z,0.0001);





        float fade=1.0-smoothstep(0.0,r,d);
        v=max(v,fade*tp.z);
    }


    gl_FragColor=vec4(v,0.0,0.0,1.0);
}
