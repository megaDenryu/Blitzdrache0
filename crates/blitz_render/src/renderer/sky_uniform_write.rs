//! 空パス定数の書き込み。書くか書かないかの判断は
//! `vulkan/uniform/sky_write_order`が持ち、ここは書く指示を受けたときだけ逆行列を求めてGPUへ反映する。
//!
//! 不変条件: 空パス資源の有無とフレーム描画入力の空の有無は常に一致する。不一致は型付きエラーにする。

use blitz_math::{クリップ, ワールド, 変換};

use super::レンダラー;
use crate::error::{レンダラーError, 空Error};
use crate::frame_input::フレーム描画入力;
use crate::vulkan::sync::フレームスロット添字;
use crate::vulkan::uniform::sky_write_order::{空パス定数の書込指示, try_calc空パス定数の書込指示};
use crate::vulkan::uniform::空パス定数内容;

impl レンダラー {
    pub(super) fn try_空パスの定数を書き込む(&self, フレーム添字: フレームスロット添字, 入力: &フレーム描画入力<'_>, ビュー射影: 変換<ワールド, クリップ>) -> Result<(), レンダラーError> {
        match try_calc空パス定数の書込指示(self.描画段階資源.空を描くか(), 入力.空.as_ref())? {
            空パス定数の書込指示::書き込む(空入力) => {
                let 逆行列 = try_calc逆ビュー射影(ビュー射影)?;
                let 内容 = 空パス定数内容::組み立てる(空入力, 逆行列);
                self.シェーダー定数.try_空パスの定数を書き込む(self.環境.device(), フレーム添字, &内容)
            }
            空パス定数の書込指示::書き込まない => Ok(()),
        }
    }
}

/// GPU境界(生型境界): クリップ座標からカメラ相対ワールドへ戻す行列を列優先配列で返す。
/// ビューと透視投影の合成は常に正則であるため逆は存在するが、外部から渡る行列が退化していれば
/// 成分が非有限になる。その場合は無言で不定の空を描かず型付きエラーにする。
fn try_calc逆ビュー射影(ビュー射影: 変換<ワールド, クリップ>) -> Result<[[f32; 4]; 4], レンダラーError> {
    let 配列 = ビュー射影.逆変換する().gpu境界用の列優先配列();
    if 配列.iter().flatten().any(|値| !値.is_finite()) {
        return Err(空Error::逆行列が非有限.into());
    }
    Ok(配列)
}
