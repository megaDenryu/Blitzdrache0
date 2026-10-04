//! コンパイル対象の分野ごとの対応表を、ビルドで実行する順序に並べる。

use super::コンパイル対象::コンパイル対象;

pub(super) const 全対応表: &[&[コンパイル対象]] = &[
    &super::spirv_compile::コンパイル表,
    &super::particle_spirv_compile::コンパイル表,
    &super::surface_flow_spirv_compile::コンパイル表,
    &super::sph_spirv_compile::コンパイル表,
    &super::ui_spirv_compile::コンパイル表,
    &super::shadow_spirv_compile::コンパイル表,
    &super::point_light_shadow_spirv_compile::コンパイル表,
    &super::sky_spirv_compile::コンパイル表,
    &super::tonemap_spirv_compile::コンパイル表,
    &super::bloom_spirv_compile::コンパイル表,
    &super::skinning_spirv_compile::コンパイル表,
    &super::atmosphere_spirv_compile::コンパイル表,
    &super::derived_environment_spirv_compile::コンパイル表,
    &super::auto_exposure_spirv_compile::コンパイル表,
    &super::local_visibility_spirv_compile::コンパイル表,
    &super::cluster_light_assignment_spirv_compile::コンパイル表,
    &super::temporal_reconstruction_spirv_compile::コンパイル表,
    &super::cloth_spirv_compile::コンパイル表,
    &super::xpbd_spirv_compile::コンパイル表,
];
