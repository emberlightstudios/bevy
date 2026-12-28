import package::{
    prepass::io as prepass_io,
    render::pbr_prepass_functions,
};

struct ShadowTransmissionOutput {
    @location(0) transmittance: vec4<f32>,
}

@fragment
fn fragment(in: prepass_io::VertexOutput) -> ShadowTransmissionOutput {
    var out: ShadowTransmissionOutput;

@if(MAY_DISCARD) {
    let base_color = pbr_prepass_functions::prepass_sample_color(in);
    let transmittance =
        vec3<f32>(1.0) - base_color.a * (vec3<f32>(1.0) - base_color.rgb);
    out.transmittance = vec4<f32>(
        clamp(transmittance, vec3<f32>(0.0), vec3<f32>(1.0)),
        1.0,
    );
} @else {
    out.transmittance = vec4<f32>(1.0);
}

    return out;
}
