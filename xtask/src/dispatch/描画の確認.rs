//! 描画検収系コマンドの割り当て。command_catalogの`render_check`分類と同じ範囲(小物・植生・布・光源など
//! 実機描画した絵と計器値で正しさを確かめる21件)を担当する。材質の絵の検収は`material_check`が持つ。

use std::process::ExitCode;

use crate::{
    自動露出, 描画対象が無いときの布, 布の夜, 布の影の順序, 布のxpbd参照, 多光源クラスタ, 距離区分の影の継ぎ目, hdr輝度, ibl_step, 個体の間引き, 個体の描画, 個体のlod, 個体のストリーミング, 点光源の影, 小物の描画, シェーダーの再読み込みの描画,
    時間再構成の目視, 目視見本の世界の目視確認, テクスチャの圧縮, 頂点の診断, 見本集落の描画,
};

pub(super) fn 描画検収コマンドを割り当てる(名前: &str, 引数一覧: &[String]) -> Option<ExitCode> {
    match 名前 {
        "prop-draw" => Some(小物の描画::小物1体の描画を確認する()),
        "village-draw" => Some(見本集落の描画::見本集落の描画を確認する()),
        "terrain-visual" => Some(目視見本の世界の目視確認::目視見本の世界を目視確認する()),
        "temporal-visual" => Some(時間再構成の目視::時間再構成を目視確認する()),
        "texture-compression" => Some(テクスチャの圧縮::テクスチャ圧縮を確認する()),
        "hdr-luminance" => Some(hdr輝度::hdr輝度を実測する()),
        "auto-exposure" => Some(自動露出::自動露出を判定する()),
        "ibl-step" => Some(ibl_step::遠方環境更新境界を実測する()),
        "instance-draw" => Some(個体の描画::植生インスタンスの描画を確認する()),
        "instance-cull" => Some(個体の間引き::植生の可視判定を確認する()),
        "instance-lod" => Some(個体のlod::植生段の切替を確認する()),
        "shader-reload-draw" => Some(シェーダーの再読み込みの描画::シェーダー差し替えの描画を確認する()),
        "instance-stream" => Some(個体のストリーミング::地形植生ストリーミングを確認する()),
        "cloth-empty" => Some(描画対象が無いときの布::視錐台外の布描画を確認する()),
        "cloth-night" => Some(布の夜::布ライティングの追従を確認する()),
        "cluster-lights" => Some(多光源クラスタ::多光源クラスタを確認する()),
        "point-light-shadow" => Some(点光源の影::点光源の影を確認する()),
        "cloth-shadow-order" => Some(布の影の順序::布の影の走査順を確認する()),
        "cloth-xpbd-reference" => Some(布のxpbd参照::布のxpbd参照比較を確認する()),
        "csm-seam" => Some(距離区分の影の継ぎ目::距離区分影の境界を確認する(引数一覧)),
        "vertex-diag" => Some(頂点の診断::頂点量の診断を確認する()),
        _ => None,
    }
}
