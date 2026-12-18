//! 変換の行列。

use blitz_design::{MValueObject, M不変Data};

use super::拡大の倍率;
use crate::幾何::{ずれ, 点, 角};

/// @proof @explain @purpose @external @contract 変換の行列とは、局所の座標の点を描く先の座標の点へ写す2行3列の行列(アフィン変換)のことである。Canvas の現在の変換(`a`〜`f`)に当たる。
/// 局所の x 軸の単位のずれの行き先(`a`, `b`)・y 軸の単位のずれの行き先(`c`, `d`)・原点の行き先(`e`, `f`)で持つ。非一様な拡大(朝顔の絵の `scale(0.15〜0.38, 1)`)を表すため、拡大を1つの数で持たない。
/// 平行移動・回転・拡大は、Canvas と同じく今の行列の内側(局所の側)へ掛ける。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 変換の行列 {
    x軸の行き先: ずれ,
    y軸の行き先: ずれ,
    原点の行き先: 点,
}

impl M不変Data for 変換の行列 {}
impl MValueObject for 変換の行列 {}

impl Default for 変換の行列 {
    /// @proof @external 何も変えない行列(単位行列)。Canvas の変換の既定。
    fn default() -> Self {
        Self {
            x軸の行き先: ずれ::from成分(1.0, 0.0),
            y軸の行き先: ずれ::from成分(0.0, 1.0),
            原点の行き先: 点::from座標(0.0, 0.0),
        }
    }
}

impl 変換の行列 {
    /// @explain @external 局所の x 軸の単位のずれ(1, 0)が写る先(Canvas の `a`, `b`)。
    pub const fn x軸の行き先(&self) -> ずれ {
        self.x軸の行き先
    }

    /// @explain @external 局所の y 軸の単位のずれ(0, 1)が写る先(Canvas の `c`, `d`)。
    pub const fn y軸の行き先(&self) -> ずれ {
        self.y軸の行き先
    }

    /// @explain @external 局所の原点が写る先(Canvas の `e`, `f`)。
    pub const fn 原点の行き先(&self) -> 点 {
        self.原点の行き先
    }

    /// @explain @external 局所の点を写した点。Canvas の `x * a + y * c + e` と `x * b + y * d + f` に当たる。
    pub fn calc写した点(&self, 局所の点: 点) -> 点 {
        self.原点の行き先 + self.calc写したずれ(ずれ::from成分(局所の点.x(), 局所の点.y()))
    }

    /// @explain @contract 局所のずれを写したずれ。平行移動を適用しない。
    pub fn calc写したずれ(&self, 局所のずれ: ずれ) -> ずれ {
        self.x軸の行き先 * 局所のずれ.x() + self.y軸の行き先 * 局所のずれ.y()
    }

    /// @explain @external 内側に平行移動を掛けた行列。Canvas の `translate(x, y)` に当たる。
    #[must_use]
    pub fn with平行移動(&self, ずれ: ずれ) -> Self {
        Self {
            原点の行き先: self.原点の行き先 + self.calc写したずれ(ずれ),
            ..*self
        }
    }

    /// @explain @external 内側に回転を掛けた行列。Canvas の `rotate(角)` に当たる。
    #[must_use]
    pub fn with回転(&self, 角: 角) -> Self {
        let (正弦, 余弦) = 角.ラジアン().sin_cos();
        Self {
            x軸の行き先: self.x軸の行き先 * 余弦 + self.y軸の行き先 * 正弦,
            y軸の行き先: self.x軸の行き先 * -正弦 + self.y軸の行き先 * 余弦,
            原点の行き先: self.原点の行き先,
        }
    }

    /// @explain @external 内側に拡大を掛けた行列。Canvas の `scale(横, 縦)` に当たる。
    #[must_use]
    pub fn with拡大(&self, 倍率: 拡大の倍率) -> Self {
        Self {
            x軸の行き先: self.x軸の行き先 * 倍率.横(),
            y軸の行き先: self.y軸の行き先 * 倍率.縦(),
            原点の行き先: self.原点の行き先,
        }
    }

    /// @explain @purpose 内側の行列で写してから、この行列で写す行列。器官を置く変換(外側)と、器官の局所の描く操作の行列(内側)を合わせるのに使う。
    #[must_use]
    pub fn calc合成した行列(&self, 内側: &変換の行列) -> Self {
        Self {
            x軸の行き先: self.calc写したずれ(内側.x軸の行き先),
            y軸の行き先: self.calc写したずれ(内側.y軸の行き先),
            原点の行き先: self.calc写した点(内側.原点の行き先),
        }
    }

    /// @explain @contract 逆の行列。行列式が0か有限でないとき(拡大の倍率が0のときなど)は、逆が無いので `None` を返す。
    pub fn calc逆行列(&self) -> Option<Self> {
        let (x軸, y軸) = (self.x軸の行き先, self.y軸の行き先);
        let 行列式 = x軸.calc外積(y軸);
        if 行列式 == 0.0 || !行列式.is_finite() {
            return None;
        }
        let x軸の行き先 = ずれ::from成分(y軸.y() / 行列式, -x軸.y() / 行列式);
        let y軸の行き先 = ずれ::from成分(-y軸.x() / 行列式, x軸.x() / 行列式);
        let 戻した原点 = x軸の行き先 * self.原点の行き先.x() + y軸の行き先 * self.原点の行き先.y();
        Some(Self {
            x軸の行き先,
            y軸の行き先,
            原点の行き先: 点::from座標(-戻した原点.x(), -戻した原点.y()),
        })
    }
}
