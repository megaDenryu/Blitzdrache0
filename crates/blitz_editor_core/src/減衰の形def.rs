//! @coupled @purpose 減衰の形: 影響半径の中で、中心から離れるほど効果を弱める式の種類と、その式。
//! 「滑らか」の式と演算の順は、チャンク編集のブラシの減衰(`blitz_chunk_editing_core` の `ブラシの減衰`)と同じにする。載せ替えたときに、ブラウザ版と同じビットの値を保つためである。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::大域メートル;

use crate::半径に対する距離の比def::半径に対する距離の比;
use crate::影響半径def::影響半径;
use crate::減衰の割合def::減衰の割合;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 減衰の形 {
    /// @explain コサインの形であり、中心では傾きが0になる。
    滑らか,
    /// @explain 中心の1から半径の縁の0まで、距離に比例して落ちる。
    直線,
    /// @explain 直線の2乗であり、中心の近くへ効果が集まる。
    鋭い,
    /// @explain 半径の中では、どの距離でも1である。
    一定,
}

impl M不変Data for 減衰の形 {}
impl MValueObject for 減衰の形 {}

impl 減衰の形 {
    /// @explain 欄に並べる順の全部の形。
    pub const 全部: [Self; 4] = [Self::滑らか, Self::直線, Self::鋭い, Self::一定];

    /// @contract @explain 中心からの距離が影響半径の中にあるときの減衰の割合。距離が半径以上か、負か、非数のときは、範囲の外であり無い。
    pub fn calc減衰の割合(self, 半径: 影響半径, 中心からの距離: 大域メートル) -> Option<減衰の割合> {
        半径に対する距離の比::from影響半径と距離(半径, 中心からの距離).map(|比| self.calc比からの減衰の割合(比))
    }

    /// @purpose @explain 半径に対する距離の比からの減衰の割合。半径を画素で数える画像のブラシのように、メートルを持たないブラシが使う。式は `calc減衰の割合` と同じである。
    pub fn calc比からの減衰の割合(self, 比: 半径に対する距離の比) -> 減衰の割合 {
        減衰の割合::from0以上1以下の値(self.calc比からの減衰の値(比))
    }

    // @coupled @contract 半径に対する距離の比から、減衰の値を計算する。演算の順は、ファイルの冒頭に書いたチャンク編集のブラシの減衰と同じである。比が0以上1未満なので、どの形の値も0以上1以下に収まる。
    // 注意: どの形も、距離(比)について増えない。画像のブラシが画素ごとに軌跡へ最も近づいた距離だけを持つ作り(`blitz_model_editing_core` の `触れた区画`)は、これに頼る。増える形を足すと、その作りが崩れる。
    fn calc比からの減衰の値(self, 比: 半径に対する距離の比) -> f64 {
        let 比 = 比.値();
        match self {
            Self::滑らか => (比 * std::f64::consts::FRAC_PI_2).cos(),
            Self::直線 => 1.0 - 比,
            Self::鋭い => {
                let 残り = 1.0 - 比;
                残り * 残り
            }
            Self::一定 => 1.0,
        }
    }
}
