//! `--dump-frame` `--dump-hdr-frame` `--dump-depth-frame` の書き出しと、読み戻した提示画像を材料にする照合の入口。外部形式への写しは対象ごとの工程が持つ。
//! どのフレームで書き出すかと書き出し先の名前は`検収の起動設定`が決め、どの対象の工程へ進むかは`検収の経路`の実行が選ぶ。
//! 親エージェントの検収工程「絵の目視監査」用(経緯: M6の影バグは検証層・
//! ピクセル判定の両方をすり抜け、絵を見ることでのみ検出できた)。
//! 提示画像の書き出しは`presentation_dump`、圧縮前のHDRの書き出しは`hdr_dump`、最終深度の書き出しは`depth_dump`が持つ。

mod cluster_assignment_check;
mod depth_dump;
mod hdr_dump;
mod indirect_probe_check;
mod presentation_dump;
mod sky_pixel_check;

pub(in crate::app) use depth_dump::try_最終深度を読み戻して書き出す;
pub(in crate::app) use hdr_dump::try_明るさ圧縮前画像を読み戻して書き出す;
pub(in crate::app) use presentation_dump::try_提示画像を読み戻して書き出す;

use crate::cli::{フレームダンプの書き出し先, 読み戻し検収起動設定};
use crate::error::起動Error;
use blitz_appearance::{カメラ相対フレームの視点, 天空の見え方};
use blitz_math::大域ワールド位置;
use blitz_render::{レンダラー, 読み戻し画像};

/// 読み戻した提示画像を材料にする3つの照合。読み戻しの工程と触れるものが重ならないため、画像を受け取ってから呼ぶ。
pub(in crate::app) fn 提示画像を照合する(
    レンダラー: &レンダラー, 画像: &読み戻し画像, 照合条件: &読み戻し検収起動設定, 視点情報: &カメラ相対フレームの視点, 天空の見え方: &天空の見え方, 大域ずらし量: 大域ワールド位置
) {
    sky_pixel_check::空代表画素を照合する(&照合条件.空の代表画素, 天空の見え方.再現条件(), 画像, 視点情報);
    indirect_probe_check::間接照明代表板を照合する(照合条件.遠方環境の検収条件, 天空の見え方.天空状態(), 画像, 視点情報, 大域ずらし量);
    if 照合条件.クラスタ選別の割り当てを報告するか {
        cluster_assignment_check::クラスタ選別の割り当て統計を報告する(レンダラー, 視点情報, 天空の見え方.ライティング());
    }
}

/// 寸法ファイルは対象によらず同じ形式で書く。検収側が画素の並びを読むためにまず要るのが幅と高さであり、
/// 対象ごとに読み手を分けると同じ2数を2通りで読むことになる。
fn try_寸法を書く(幅: u32, 高さ: u32, 書き出し先: &フレームダンプの書き出し先) -> Result<(), 起動Error> {
    let 寸法のファイル = 書き出し先.try_寸法().map_err(|理由| 起動Error::フレームダンプ失敗(理由.to_string()))?;
    try_ファイルへ書く(
        &寸法のファイル,
        format!(
            "{幅} {高さ}
"
        )
        .as_bytes(),
    )
}

/// 書き出すファイル1つへ書く。失敗の文にはファイルを載せる。
fn try_ファイルへ書く(ファイル: &blitz_file::絶対ファイルパス, 内容: &[u8]) -> Result<(), 起動Error> {
    ファイル.try_一時ファイル経由で書き込む(内容).map_err(|誤り| 起動Error::フレームダンプ失敗(format!("{ファイル}: {誤り}")))
}
