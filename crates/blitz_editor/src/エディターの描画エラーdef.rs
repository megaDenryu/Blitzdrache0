//! エディターの描画エラー: ウィンドウを開いた後の1回の描画の途中で起こる失敗。

use blitz_appearance::露出倍率Error;
use blitz_chunk_editing_view::地面の表示Error;
use blitz_display::表示の据え付けdef::{表示の据え付けError, 論理座標の矩形Error};
use blitz_render::レンダラーError;
use blitz_scene_conversion::描画入力の変換Error;
use thiserror::Error;

/// エディターの描画エラーとは、UIの変換とGPUへの反映・シーンビューの欄の矩形の読み取り・描画項目の詰め直し・見え方の露出・レンダラーの描画・開いているファイルの地面の焼きと載せ替え(地形の焼き直しの計測の差し替えを含む)のどれかが失敗したことである。
#[derive(Debug, Error)]
pub(crate) enum エディターの描画Error {
    #[error("画面のUIを変換してGPUへ反映できなかった: {0}")]
    画面を描けなかった(表示の据え付けError),
    #[error("シーンビューの欄の矩形を論理座標の矩形にできなかった: {0}")]
    欄の矩形を読めなかった(#[from] 論理座標の矩形Error),
    #[error("描画項目の発行の受け皿を詰め直せなかった: {0}")]
    描画項目を詰め直せなかった(#[from] 描画入力の変換Error),
    #[error("見え方の露出倍率を作れなかった: {0}")]
    露出倍率を作れなかった(#[from] 露出倍率Error),
    #[error("レンダラーが描画に失敗した: {0}")]
    レンダラーが失敗した(#[from] レンダラーError),
    #[error("地面を焼いて表示するか表示し直すことができなかった: {0}")]
    地面を表示し直せなかった(#[from] 地面の表示Error),
}
