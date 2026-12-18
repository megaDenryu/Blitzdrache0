//! @explain @purpose @coupled 座標軸: 配置情報の位置・回転・大きさの欄とギズモが名指す、x・y・z の軸のどれか。
//! ワールドでは x が東、y が上、z が南の正の向きである(エディターのシーンビューとゲームのワールドと同じ。`blitz_engine` の `チャンク座標::calc大域原点` が東西の番号を x、南北の番号を z へ置く)。
//! 軸ごとの値を x・y・z の順の配列で持つときの添字と、軸のまわりに回すクォータニオンと、`blitz_math` の符号付きの座標軸への対応は、この型だけが決める。
//! この型を層3に置く理由は、層5のチャンク編集のコアとモデル編集のコア・層4のギズモが、同じ軸を名指すためである。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{クォータニオン, クォータニオンの生成Error, ラジアン, 空間, 符号付きの座標軸};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum 座標軸 {
    /// @explain x の軸。ワールドでは東の向き。
    X,
    /// @explain y の軸。ワールドでは上の向き。
    Y,
    /// @explain z の軸。ワールドでは南の向き。
    Z,
}

impl M不変Data for 座標軸 {}
impl MValueObject for 座標軸 {}

impl 座標軸 {
    pub const 全部: [Self; 3] = [Self::X, Self::Y, Self::Z];

    /// @explain 欄の見出しに添える軸の表記。
    pub fn 表記(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
            Self::Z => "z",
        }
    }

    /// @explain 軸の正の向きの方角の語。x は東、y は上、z は南である。画面に軸と方角を結ぶ文を出すときは、この語を使う。
    pub fn 方角の語(self) -> &'static str {
        match self {
            Self::X => "東",
            Self::Y => "上",
            Self::Z => "南",
        }
    }

    /// @explain 軸ごとの値を x・y・z の順に並べた配列の中の、この軸の添字。
    pub fn 添字(self) -> usize {
        match self {
            Self::X => 0,
            Self::Y => 1,
            Self::Z => 2,
        }
    }

    /// @explain @contract この軸のまわりに角度だけ回すクォータニオン。正の角度は、軸の正の向きから見て反時計回り(右手の回転)である。角度が有限でなければ拒み、`blitz_math` のクォータニオンの生成の失敗をそのまま返す。
    pub fn try_calc角度だけ回すクォータニオン<入力空間: 空間, 出力空間: 空間>(self, 角度: ラジアン) -> Result<クォータニオン<入力空間, 出力空間>, クォータニオンの生成Error> {
        クォータニオン::try_from座標軸のまわりの角度(self.to符号付きの座標軸(), 角度)
    }

    /// @explain この軸の正の向きの、`blitz_math` の符号付きの座標軸。x・y・z は第一軸・第二軸・第三軸である。`回転の角度の組` の角度を軸で読み書きするときに使う。
    pub fn to符号付きの座標軸(self) -> 符号付きの座標軸 {
        match self {
            Self::X => 符号付きの座標軸::第一軸の正,
            Self::Y => 符号付きの座標軸::第二軸の正,
            Self::Z => 符号付きの座標軸::第三軸の正,
        }
    }
}
