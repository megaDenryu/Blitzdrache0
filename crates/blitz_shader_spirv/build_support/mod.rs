//! ビルド時シェーダーコンパイルの入口。slangcの発見と各エントリのコンパイルを束ねる。
//! シェーダーはimportでモジュール分割されているため、rerun-if-changedはshaders/
//! ディレクトリ内の全.slangファイルへ拡張する(scene.slang単体を見るだけでは
//! pbr.slang等の変更を取りこぼす)。

mod atmosphere_spirv_compile;
mod auto_exposure_spirv_compile;
mod bloom_spirv_compile;
mod cloth_spirv_compile;
mod cluster_light_assignment_spirv_compile;
mod derived_environment_spirv_compile;
mod local_visibility_spirv_compile;
mod particle_spirv_compile;
mod point_light_shadow_spirv_compile;
mod rerun_registration;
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
#[path = "埋め込みシェーダーの宣言.rs"]
mod 埋め込みシェーダーの宣言;

use std::env;
use std::path::PathBuf;

const シェーダーディレクトリ相対パス: &str = "../../shaders";
const エントリファイル名: &str = "scene.slang";
const 粒子エントリファイル名: &str = "particle.slang";
const 表面流エントリファイル名: &str = "surface_flow.slang";
const 粒子法流体エントリファイル名: &str = "sph.slang";
const UIエントリファイル名: &str = "ui.slang";
const シャドウエントリファイル名: &str = "shadow.slang";
const 点光源の影のエントリファイル名: &str = "point_light_shadow.slang";
const 明るさの圧縮エントリファイル名: &str = "tonemap.slang";
const 光のにじみ縮小側エントリファイル名: &str = "bloom_down.slang";
const 光のにじみ拡大側エントリファイル名: &str = "bloom_up.slang";
const スキニングエントリファイル名: &str = "skinning.slang";

pub(crate) fn シェーダーをビルドする() -> Result<(), String> {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").map_err(|誤り| format!("CARGO_MANIFEST_DIR環境変数が取得できない: {誤り}"))?;
    let シェーダーディレクトリ絶対パス = PathBuf::from(&manifest_dir).join(シェーダーディレクトリ相対パス);
    rerun_registration::シェーダーの変更監視をcargoへ登録する(&シェーダーディレクトリ絶対パス)?;

    let out_dir = env::var("OUT_DIR").map_err(|誤り| format!("OUT_DIR環境変数が取得できない: {誤り}"))?;
    let 出力先ディレクトリ = PathBuf::from(out_dir);
    let slangc = slangc_locate::slangc実行ファイルを探す()?;

    let ソース絶対パス = シェーダーディレクトリ絶対パス.join(エントリファイル名);
    spirv_compile::頂点と画素段をコンパイルする(&slangc, &ソース絶対パス, &出力先ディレクトリ)?;
    spirv_compile::残りのシーンの画素段をコンパイルする(&slangc, &シェーダーディレクトリ絶対パス, &出力先ディレクトリ)?;

    let 粒子ソース絶対パス = シェーダーディレクトリ絶対パス.join(粒子エントリファイル名);
    particle_spirv_compile::三エントリをコンパイルする(&slangc, &粒子ソース絶対パス, &出力先ディレクトリ)?;
    let 表面流ソース絶対パス = シェーダーディレクトリ絶対パス.join(表面流エントリファイル名);
    surface_flow_spirv_compile::三エントリをコンパイルする(&slangc, &表面流ソース絶対パス, &出力先ディレクトリ)?;
    let 粒子法流体ソース絶対パス = シェーダーディレクトリ絶対パス.join(粒子法流体エントリファイル名);
    sph_spirv_compile::三エントリをコンパイルする(&slangc, &粒子法流体ソース絶対パス, &出力先ディレクトリ)?;

    let uiソース絶対パス = シェーダーディレクトリ絶対パス.join(UIエントリファイル名);
    ui_spirv_compile::頂点と画素段をコンパイルする(&slangc, &uiソース絶対パス, &出力先ディレクトリ)?;

    let シャドウソース絶対パス = シェーダーディレクトリ絶対パス.join(シャドウエントリファイル名);
    shadow_spirv_compile::頂点と画素段をコンパイルする(&slangc, &シャドウソース絶対パス, &出力先ディレクトリ)?;

    let 点光源の影のソース絶対パス = シェーダーディレクトリ絶対パス.join(点光源の影のエントリファイル名);
    point_light_shadow_spirv_compile::頂点と画素段をコンパイルする(&slangc, &点光源の影のソース絶対パス, &出力先ディレクトリ)?;

    sky_spirv_compile::全部をコンパイルする(&slangc, &シェーダーディレクトリ絶対パス, &出力先ディレクトリ)?;

    let 明るさの圧縮ソース絶対パス = シェーダーディレクトリ絶対パス.join(明るさの圧縮エントリファイル名);
    tonemap_spirv_compile::頂点と画素段をコンパイルする(&slangc, &明るさの圧縮ソース絶対パス, &出力先ディレクトリ)?;

    let 光のにじみ縮小側パス = シェーダーディレクトリ絶対パス.join(光のにじみ縮小側エントリファイル名);
    bloom_spirv_compile::縮小側をコンパイルする(&slangc, &光のにじみ縮小側パス, &出力先ディレクトリ)?;

    let 光のにじみ拡大側パス = シェーダーディレクトリ絶対パス.join(光のにじみ拡大側エントリファイル名);
    bloom_spirv_compile::拡大側をコンパイルする(&slangc, &光のにじみ拡大側パス, &出力先ディレクトリ)?;

    let スキニングパス = シェーダーディレクトリ絶対パス.join(スキニングエントリファイル名);
    skinning_spirv_compile::コンピュートをコンパイルする(&slangc, &スキニングパス, &出力先ディレクトリ)?;

    atmosphere_spirv_compile::全部をコンパイルする(&slangc, &シェーダーディレクトリ絶対パス, &出力先ディレクトリ)?;
    auto_exposure_spirv_compile::全部をコンパイルする(&slangc, &シェーダーディレクトリ絶対パス, &出力先ディレクトリ)?;
    local_visibility_spirv_compile::全部をコンパイルする(&slangc, &シェーダーディレクトリ絶対パス, &出力先ディレクトリ)?;
    cluster_light_assignment_spirv_compile::クラスタ選別のエントリをコンパイルする(&slangc, &シェーダーディレクトリ絶対パス, &出力先ディレクトリ)?;
    temporal_reconstruction_spirv_compile::頂点と画素段をコンパイルする(&slangc, &シェーダーディレクトリ絶対パス, &出力先ディレクトリ)?;

    cloth_spirv_compile::全部をコンパイルする(&slangc, &シェーダーディレクトリ絶対パス, &出力先ディレクトリ)?;
    xpbd_spirv_compile::全部をコンパイルする(&slangc, &シェーダーディレクトリ絶対パス, &出力先ディレクトリ)?;
    埋め込みシェーダーの宣言::静的値の宣言の出力先::生成する(出力先ディレクトリ)
        .静的値の宣言を書き出す()
        .map_err(|誤り| format!("埋め込みシェーダーの静的値の宣言を書き出せない: {誤り}"))
}
