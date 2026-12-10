//! 文書全体の知らせ: シーンの木を歩く前に決まる、ファイル全体についての知らせ(捨てるシーンとノード・読まない光源とアニメーションと拡張・写さないサンプラーと両面の指定)を集め手へ足す。

use gltf::{texture::WrappingMode, Document};

use crate::{ノードの到達範囲, 取り込みの知らせ, 知らせの集め手};

const 光源の拡張の名前: &str = "KHR_lights_punctual";

/// ファイル全体についての知らせを、集め手へ足す。取り込むシーン以外のシーンの数・どのシーンからも届かないノードの数・光源・アニメーション・読まない拡張・既定でないサンプラーと両面の材質である。
pub(crate) fn 足す(文書: &Document, 集め手: &mut 知らせの集め手) {
    let 別のシーンの数 = 文書.scenes().count().saturating_sub(1);
    if 別のシーンの数 > 0 {
        集め手.知らせを足す(取り込みの知らせ::別のシーンを捨てた { 数: 別のシーンの数 });
    }
    let 届かないノードの数 = ノードの到達範囲::from全部のシーン(文書).届かないノードの数();
    if 届かないノードの数 > 0 {
        集め手.知らせを足す(取り込みの知らせ::シーンに入らないノードを捨てた { 数: 届かないノードの数 });
    }
    let 使う拡張list: Vec<String> = 文書.extensions_used().map(str::to_owned).collect();
    if 使う拡張list.iter().any(|名前| 名前 == 光源の拡張の名前) {
        集め手.知らせを足す(取り込みの知らせ::光源を読まない);
    }
    let 読まない拡張list: Vec<String> = 使う拡張list.into_iter().filter(|名前| 名前 != 光源の拡張の名前).collect();
    if !読まない拡張list.is_empty() {
        集め手.知らせを足す(取り込みの知らせ::拡張を読まない { 名前list: 読まない拡張list });
    }
    if 文書.animations().next().is_some() {
        集め手.知らせを足す(取り込みの知らせ::アニメーションを読まない);
    }
    if 既定でないサンプラーか両面の材質があるか(文書) {
        集め手.知らせを足す(取り込みの知らせ::サンプラーと両面の指定を写さない);
    }
}

// ファイルに、補間を指定したか繰り返しを既定(REPEAT)にしていないサンプラーか、両面の材質があるか。
fn 既定でないサンプラーか両面の材質があるか(文書: &Document) -> bool {
    let 既定でないサンプラーがあるか = 文書
        .samplers()
        .any(|サンプラー| サンプラー.mag_filter().is_some() || サンプラー.min_filter().is_some() || サンプラー.wrap_s() != WrappingMode::Repeat || サンプラー.wrap_t() != WrappingMode::Repeat);
    既定でないサンプラーがあるか || 文書.materials().any(|材質| 材質.double_sided())
}
