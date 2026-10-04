//! ビルドスクリプトで使う型と、コンパイル対象の宣言のモジュール。

mod atmosphere_spirv_compile;
mod auto_exposure_spirv_compile;
mod bloom_spirv_compile;
mod cloth_spirv_compile;
mod cluster_light_assignment_spirv_compile;
mod derived_environment_spirv_compile;
mod local_visibility_spirv_compile;
mod particle_spirv_compile;
mod point_light_shadow_spirv_compile;
mod shadow_spirv_compile;
mod skinning_spirv_compile;
mod sky_spirv_compile;
mod slangc_entry_compile;
mod slangc_locate;
mod sph_spirv_compile;
mod spirv_compile;
mod surface_flow_spirv_compile;
mod temporal_reconstruction_spirv_compile;
mod tonemap_spirv_compile;
mod ui_spirv_compile;
mod xpbd_spirv_compile;
#[path = "エントリ指定.rs"]
mod エントリ指定;
#[path = "コンパイル対象.rs"]
mod コンパイル対象;
#[path = "コンパイル結果のファイル名.rs"]
mod コンパイル結果のファイル名;
#[path = "シェーダーのコンパイル表.rs"]
mod シェーダーのコンパイル表;
#[path = "シェーダーのソースファイル名.rs"]
mod シェーダーのソースファイル名;
#[path = "シェーダーの入力ファイル.rs"]
mod シェーダーの入力ファイル;
#[path = "シェーダーの出力ファイル.rs"]
mod シェーダーの出力ファイル;
#[path = "シェーダーの置き場.rs"]
pub(crate) mod シェーダーの置き場;
#[path = "シェーダービルドエラー.rs"]
pub(crate) mod シェーダービルドエラー;
#[path = "ビルドの出力先.rs"]
pub(crate) mod ビルドの出力先;
#[path = "埋め込みシェーダーの宣言.rs"]
mod 埋め込みシェーダーの宣言;

pub(crate) use slangc_entry_compile::シェーダーのコンパイル;
pub(crate) use slangc_locate::スラングコンパイラの所在;
pub(crate) use 埋め込みシェーダーの宣言::静的値の宣言の出力先;
