
// Variables defined with var can be modified but must specify their type. Variables created with let can have their types inferred, but their value cannot be changed during the shader.

struct CameraUniform {
    view_pos: vec4<f32>,
    view_proj: mat4x4<f32>,
};

@group(1) @binding(0) // 1.
var<uniform> camera: CameraUniform;

@group(2) @binding(0)
var<uniform> toggles: vec4<f32>; // toggles.x = ao_strength


struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) tex_coords: vec2<f32>,
    @location(3) light: f32,
};
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec3<f32>,
    @location(1) tex_coords: vec2<f32>,
    @location(3) light: f32,
};

/*struct InstanceInput {
    @location(5) model_matrix_0: vec4<f32>,
    @location(6) model_matrix_1: vec4<f32>,
    @location(7) model_matrix_2: vec4<f32>,
    @location(8) model_matrix_3: vec4<f32>,
};
*/
@vertex
fn vs_main(
    model: VertexInput,
    //instance: InstanceInput,
) -> VertexOutput {

    /*let model_matrix = mat4x4<f32>(
        instance.model_matrix_0,
        instance.model_matrix_1,
        instance.model_matrix_2,
        instance.model_matrix_3,
    );*/

    var out: VertexOutput;

    out.color = model.color;
    out.tex_coords = model.tex_coords;
    out.light = model.light;//*toggles.ao_strength;

    //out.clip_position = camera.view_proj * model_matrix * vec4<f32>(model.position, 1.0);
    out.clip_position = camera.view_proj * vec4<f32>(model.position, 1.0);

    return out;
}

// Fragment shader

@group(0) @binding(0)
var t_diffuse: texture_2d<f32>;
@group(0) @binding(1)
var s_diffuse: sampler;


@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {

    //let view_dir = normalize(camera.view_pos.xyz - in.world_position);
    //let reflect_dir = reflect(-light_dir, in.world_normal);

    //return vec4<f32>(in.color*in.light, 1.0);
    let output = textureSample(t_diffuse, s_diffuse, in.tex_coords);//*in.light;
    if(output.a < 0.5) {
        discard;
    }
    let light = mix(1.0,in.light, toggles.x);
    let lit_color = vec4<f32>(output.rgb * light, output.a);
    return lit_color;
}

/*@fragment
fn fs_debug_main(in: VertexOutput) -> @location(0) vec4<f32> {
    //return vec4<f32>(1.0, 0.2, 0.1, 1.0);

    let dx = in.clip_position.x/screenProperties.width;
    let dy = in.clip_position.y/screenProperties.height;

    let amplifier = 1000.0;
    return vec4<f32>(abs(dx * amplifier), abs((dx + dy) * amplifier/2), abs(dy * amplifier), 1.0);
}*/