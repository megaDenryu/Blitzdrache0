//! @explain @purpose 読み戻した提示画像の書き出しの工程。受け取るのは読み戻した提示画像とダンプ先である。
//!
//! 書き出す形式は`<ベース名>.raw`(RGBA8連結)と`<ベース名>.size`(幅 高さ)である。
//! 読み戻しをこの工程に持たせないのは、代表画素の照合が同じ画像を検収の設定と天空とカメラと一緒に読み、見え方の手順を閉じる組がそのフレームの描画の報告を読むためである。読み戻しと照合を呼ぶ順序は呼び出し元の振り分けが持つ。

use blitz_render::読み戻し画像;

use super::{try_ファイルへ書く, try_寸法を書く};
use crate::cli::フレームダンプの書き出し先;
use crate::error::起動Error;

pub(in crate::app) fn try_write提示画像(画像: &読み戻し画像, 書き出し先: &フレームダンプの書き出し先) -> Result<(), 起動Error> {
    let 幅 = 画像.幅();
    let 高さ = 画像.高さ();
    let mut バイト列 = Vec::with_capacity(usize::try_from(u64::from(幅) * u64::from(高さ) * 4).unwrap_or(0));
    for y in 0..高さ {
        for x in 0..幅 {
            let ピクセル = 画像.ピクセル(x, y).unwrap_or([0, 0, 0, 0]);
            バイト列.extend_from_slice(&ピクセル);
        }
    }

    let 提示画像のパス = 書き出し先.try_提示画像().map_err(|理由| 起動Error::フレームダンプ失敗(理由.to_string()))?;
    try_ファイルへ書く(&提示画像のパス, &バイト列)?;
    try_寸法を書く(幅, 高さ, 書き出し先)?;
    println!("[dump-frame] 書き出した: {}", 提示画像のパス);
    Ok(())
}
