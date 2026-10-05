//! 描画と読み戻しに使う埋め込みシェーダーの組み立て。XPBDの計測と報告のシェーダーはアプリが組む。

#[path = "シェーダー/embedded_auto_exposure_shaders.rs"]
mod embedded_auto_exposure_shaders;
#[path = "シェーダー/embedded_cloth_shaders.rs"]
mod embedded_cloth_shaders;
#[path = "シェーダー/embedded_cluster_light_assignment_shader.rs"]
mod embedded_cluster_light_assignment_shader;
#[path = "シェーダー/embedded_derived_environment_shaders.rs"]
pub(crate) mod embedded_derived_environment_shaders;
#[path = "シェーダー/embedded_distant_environment_shader.rs"]
pub(crate) mod embedded_distant_environment_shader;
#[path = "シェーダー/embedded_local_visibility_shaders.rs"]
mod embedded_local_visibility_shaders;
#[path = "シェーダー/embedded_shaders.rs"]
pub(crate) mod embedded_shaders;
#[path = "シェーダー/embedded_sky_shaders.rs"]
mod embedded_sky_shaders;
#[path = "シェーダー/embedded_temporal_reconstruction_shaders.rs"]
mod embedded_temporal_reconstruction_shaders;
#[path = "シェーダー/埋め込みシェーダーの組み立て.rs"]
pub(crate) mod 埋め込みシェーダーの組み立て;
#[path = "シェーダー/契約ごとの画素段のspirv.rs"]
mod 契約ごとの画素段のspirv;
#[path = "シェーダー/契約と材質変種ごとの画素段のspirv.rs"]
mod 契約と材質変種ごとの画素段のspirv;
